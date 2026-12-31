//! Content the engine dropped and may ask again.
//!
//! A retained entry is an ordinary live entry of the book that only this
//! index names: [`ResourceBook::retain`] takes it from the engine's release,
//! [`ResourceBook::reuse`] hands it to the next ask of the same content, and
//! [`ResourceBook::bound_retained`] lets go of what is past its room. The
//! content must be one that nobody writes any more: an entry goes back to use
//! while older GPU work may still read it.
//!
//! The index has its own lock, never held together with a shard's.
//!
//! Levels a live texture holds and its slot gave up are the second kind of
//! entry ([`super::given_up`]).
//!
//! Small dropped content has a room of its own ([`Rooms`]), and there what is
//! worth least leaves first. Everything else stands in one list by age. An
//! entry is in one of the two orders, and one index names them all.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard};

use enginehook_telemetry::{count, counters};

use super::{Backend, Key, Plan, QueueUse, Refusal, ResourceBook};
use crate::budget::{Rooms, SMALL_MOST, small_apart};

counters! {
    // Entries the engine dropped that stayed (units: bytes).
    pub RETAINED_KEPT = "retained/kept-bytes";
    // Entries handed to a new ask of their content (units: bytes).
    pub RETAINED_REUSED = "retained/reused-bytes";
    // Asks that found their content too short, and released it.
    pub RETAINED_SHORT = "retained/short";
    // Entries that left for the bound (units: bytes).
    pub RETAINED_PUSHED_OUT = "retained/pushed-out-bytes";
    // Of the two above, the entries of the small room (units: bytes).
    pub SMALL_REUSED = "retained/small-reused-bytes";
    pub SMALL_PUSHED_OUT = "retained/small-pushed-out-bytes";
}

/// What an entry holds, named by where its bytes come from (never by the
/// bytes): two entries of one name hold the same content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Content(pub u128);

#[derive(Clone, Copy)]
struct Kept {
    key: Key,
    bytes: u64,
    place: Place,
}

/// Where a dropped entry stands: its age in [`Index::order`], or its worth and
/// age in [`Index::small`].
#[derive(Clone, Copy)]
enum Place {
    Large(u64),
    Small((u64, u64)),
}

impl Kept {
    fn is_small(&self) -> bool {
        matches!(self.place, Place::Small(_))
    }
}

/// What a small entry is worth when the last one that left was worth `clock`:
/// the cost of its return per byte, on top of the clock, so an entry nobody
/// asks for is overtaken in time (GreedyDual-Size, Cao and Irani 1997). A read
/// costs its bytes and as much again as [`SMALL_MOST`] bytes, however short.
fn worth(clock: u64, bytes: u64) -> u64 {
    /// Steps of the worth in one unit of cost per byte.
    const SCALE: u64 = 1 << 16;
    clock + (SMALL_MOST + bytes) * SCALE / bytes.max(1)
}

/// An entry of the age list.
#[derive(Clone, Copy)]
pub(super) enum Aged {
    Dropped(Content),
    /// The texture that holds the levels.
    GivenUp(Key),
}

/// What one step of [`ResourceBook::bound_retained`] did.
enum Step {
    /// Its entry: the caller's to release.
    Release(Kept),
    /// A texture chosen to be made shorter, or one that waits for that.
    Shrink,
    /// The bound holds, or nothing is left to go.
    Done,
}

/// The walk of [`ResourceBook::bound_retained`] over the age list.
#[derive(Default)]
struct Walk {
    /// The next age to look at.
    next: u64,
    /// Bytes of the passed entries that wait for room: they go too.
    waiting: u64,
}

#[derive(Default)]
pub(super) struct Index {
    kept: HashMap<Content, Kept>,
    /// Oldest first.
    pub(super) order: BTreeMap<u64, Aged>,
    /// Small dropped content, the least worth first ([`worth`]).
    small: BTreeMap<(u64, u64), Content>,
    /// The worth of the last small entry that left.
    clock: u64,
    next: u64,
    /// Bytes of all dropped content, and of [`Self::small`] alone.
    bytes: u64,
    small_bytes: u64,
    /// The levels live textures hold for nobody.
    pub(super) given: super::given_up::Given,
}

impl Index {
    /// Files `entry` as the newest; answers its place.
    pub(super) fn age(&mut self, entry: Aged) -> u64 {
        let at = self.next;
        self.next += 1;
        self.order.insert(at, entry);
        at
    }

    /// A place in the order of ages for an entry that is not in the age list:
    /// what tells it from a later entry of the same name.
    pub(super) fn stamp(&mut self) -> u64 {
        let at = self.next;
        self.next += 1;
        at
    }

    fn insert(&mut self, content: Content, key: Key, bytes: u64) {
        let place = if bytes <= SMALL_MOST && small_apart() {
            let at = (worth(self.clock, bytes), self.next);
            self.next += 1;
            self.small.insert(at, content);
            self.small_bytes += bytes;
            Place::Small(at)
        } else {
            Place::Large(self.age(Aged::Dropped(content)))
        };
        self.kept.insert(content, Kept { key, bytes, place });
        self.bytes += bytes;
    }

    fn remove(&mut self, content: Content) -> Option<Kept> {
        let kept = self.kept.remove(&content)?;
        match kept.place {
            Place::Large(at) => {
                self.order.remove(&at);
            }
            Place::Small(at) => {
                self.small.remove(&at);
                self.small_bytes -= kept.bytes;
            }
        }
        self.bytes -= kept.bytes;
        Some(kept)
    }

    #[cfg(test)]
    pub(super) fn holds(&self, content: Content) -> bool {
        self.kept.contains_key(&content)
    }

    /// The next entry to go: none while both sides together are inside their
    /// rooms, then of the side that is past its own. If the small side is not,
    /// the other one is.
    fn step(&mut self, rooms: Rooms, walk: &mut Walk) -> Step {
        if (self.bytes + self.given.listed).saturating_sub(walk.waiting) <= rooms.total() {
            return Step::Done;
        }
        if self.small_bytes > rooms.small {
            let Some((&(worth, _), &content)) = self.small.first_key_value() else { return Step::Done };
            self.clock = worth;
            return self.remove(content).map_or(Step::Done, Step::Release);
        }
        let Some((&at, &entry)) = self.order.range(walk.next..).next() else { return Step::Done };
        walk.next = at + 1;
        match entry {
            Aged::Dropped(content) => self.remove(content).map_or(Step::Done, Step::Release),
            Aged::GivenUp(key) => {
                let (bytes, chosen) = self.given.choose(key, walk.waiting != 0);
                if chosen {
                    self.order.remove(&at);
                } else {
                    walk.waiting += bytes;
                }
                Step::Shrink
            }
        }
    }
}

/// The index of one book.
#[derive(Default)]
pub(super) struct Retained {
    index: Mutex<Index>,
    /// Bytes retained at most; 0 until [`ResourceBook::bound_retained`].
    bound: AtomicU64,
    /// [`Index::bytes`] and [`Index::small_bytes`], read without the lock.
    bytes: AtomicU64,
    small_bytes: AtomicU64,
    /// The bytes of [`Index::given`], read without the lock.
    pub(super) given_bytes: AtomicU64,
    /// Shorter textures waiting for their exchange, read without the lock.
    pub(super) made: AtomicUsize,
}

impl Retained {
    /// Every change is whole before a panic could leave it.
    pub(super) fn lock(&self) -> MutexGuard<'_, Index> {
        self.index.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// The figures of the dropped content that are read without the lock.
    fn tell(&self, index: &Index) {
        self.bytes.store(index.bytes, Relaxed);
        self.small_bytes.store(index.small_bytes, Relaxed);
    }
}

impl<B: Backend> ResourceBook<B> {
    /// The engine released `key`, `bytes` of `content` nobody writes any
    /// more: it stays for the next ask, or is released when it is larger than
    /// the bound. Of two entries of one content the larger stays. Answers
    /// whether `key` stayed; it is the index's from now on either way.
    pub fn retain(&self, key: Key, content: Content, bytes: u64) -> Result<bool, Refusal> {
        // Live, or refused before anything changes.
        self.with(key, |_, _| ())?;
        let out = if bytes > self.retained.bound.load(Relaxed) {
            Some(key)
        } else {
            let mut index = self.retained.lock();
            let earlier = index.remove(content);
            let (stays, goes) = match earlier {
                Some(e) if e.bytes > bytes => ((e.key, e.bytes), Some(key)),
                other => ((key, bytes), other.map(|e| e.key)),
            };
            index.insert(content, stays.0, stays.1);
            self.retained.tell(&index);
            goes
        };
        if let Some(goes) = out {
            self.release(goes, QueueUse::NONE)?;
        }
        let stayed = out != Some(key);
        if stayed {
            count!(RETAINED_KEPT, bytes);
        }
        Ok(stayed)
    }

    /// The entry holding `content`, when `fits` accepts it: the caller's from
    /// now on. One that does not fit is released: the caller makes a better one.
    pub fn reuse(&self, content: Content, fits: impl FnOnce(&B::Host, &Plan) -> bool) -> Result<Option<Key>, Refusal> {
        let taken = {
            let mut index = self.retained.lock();
            let taken = index.remove(content);
            self.retained.tell(&index);
            taken
        };
        let Some(kept) = taken else { return Ok(None) };
        if self.with(kept.key, fits)? {
            count!(RETAINED_REUSED, kept.bytes);
            if kept.is_small() {
                count!(SMALL_REUSED, kept.bytes);
            }
            return Ok(Some(kept.key));
        }
        count!(RETAINED_SHORT);
        self.release(kept.key, QueueUse::NONE)?;
        Ok(None)
    }

    /// Sets the rooms of what is held for nobody and lets go of what is past
    /// them, of small content the least worth and of the rest the oldest:
    /// dropped content is released, a texture with given-up levels is chosen to
    /// be made shorter ([`Self::next_shrink`]). One that has to wait for room
    /// counts as gone, so no younger content goes in its place.
    /// Answers how much dropped content went. Called off the engine's threads.
    pub fn bound_retained(&self, rooms: Rooms) -> Result<usize, Refusal> {
        self.retained.bound.store(rooms.total(), Relaxed);
        let mut gone = 0;
        let mut walk = Walk::default();
        loop {
            // One at a time: an ask waits for one map change, not for a sweep.
            let step = {
                let mut index = self.retained.lock();
                let step = index.step(rooms, &mut walk);
                self.retained.tell(&index);
                step
            };
            match step {
                Step::Release(kept) => {
                    count!(RETAINED_PUSHED_OUT, kept.bytes);
                    if kept.is_small() {
                        count!(SMALL_PUSHED_OUT, kept.bytes);
                    }
                    self.release(kept.key, QueueUse::NONE)?;
                    gone += 1;
                }
                Step::Shrink => {}
                Step::Done => return Ok(gone),
            }
        }
    }

    /// Bytes retained now (no lock).
    pub fn retained_bytes(&self) -> u64 {
        self.retained.bytes.load(Relaxed)
    }

    /// Those of small content alone (no lock).
    pub fn retained_small_bytes(&self) -> u64 {
        self.retained.small_bytes.load(Relaxed)
    }

    /// Entries retained now.
    pub fn retained_len(&self) -> usize {
        self.retained.lock().kept.len()
    }

    /// Those of small content alone.
    pub fn retained_small_len(&self) -> usize {
        self.retained.lock().small.len()
    }
}
