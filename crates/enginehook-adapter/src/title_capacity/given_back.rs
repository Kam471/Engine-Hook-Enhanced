//! Descriptor slots the title gives back.
//!
//! The title keeps the free slots of single views in a chain by number: a free
//! one's first word names the next. Its release puts the slot in front, and the
//! next view that is made gets it. On the console the card is a frame behind at
//! most; here it is further behind, and a list still being recorded may name the
//! slot too. A view is written into the heap the card reads at once, so a slot
//! that went back too early showed those lists another resource's view. Now it
//! goes back once [`FRAMES`] frames ended and the card is through with every
//! list that may read it. (Origin: NOTICE.)

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use enginehook_core::resources::QueueUse;
use enginehook_d3d12::console::queue::RetireClocks;

use super::slots;

/// Frame ends a slot is held for at least: a list recorded over more than one
/// frame still names it.
const FRAMES: u64 = 3;
/// Slots held at most. Nobody who takes one from an empty chain goes on, so
/// past this the oldest go back early, as all did before.
const MOST: usize = 100_000;

/// The slots given back within one frame, and the card's values then.
struct Batch {
    ended: u64,
    used: QueueUse,
    slots: Vec<usize>,
}

struct Held {
    frame: u64,
    open: Vec<usize>,
    waiting: VecDeque<Batch>,
    count: usize,
    most: usize,
    early: u64,
}

impl Held {
    const fn new() -> Self {
        Held { frame: 0, open: Vec::new(), waiting: VecDeque::new(), count: 0, most: 0, early: 0 }
    }

    /// Holds `slot`; what has to go back early for it.
    fn give(&mut self, slot: usize) -> Vec<usize> {
        self.open.push(slot);
        self.count += 1;
        self.most = self.most.max(self.count);
        if self.count <= MOST {
            return Vec::new();
        }
        let early = self.waiting.pop_front().map_or_else(|| std::mem::take(&mut self.open), |batch| batch.slots);
        self.count -= early.len();
        self.early += early.len() as u64;
        early
    }

    /// A frame ended: what no list reads any more.
    fn frame(&mut self, order: &dyn RetireClocks) -> Vec<usize> {
        self.frame += 1;
        if !self.open.is_empty() {
            let slots = std::mem::take(&mut self.open);
            self.waiting.push_back(Batch { ended: self.frame, used: order.issued_all(), slots });
        }
        if self.waiting.front().is_none_or(|batch| batch.ended + FRAMES > self.frame) {
            return Vec::new();
        }
        let (retired, mut done) = (order.retired_all(), Vec::new());
        while let Some(batch) =
            self.waiting.pop_front_if(|batch| batch.ended + FRAMES <= self.frame && batch.used.passed(&retired))
        {
            done.extend(batch.slots);
        }
        self.count -= done.len();
        done
    }
}

static HELD: Mutex<Held> = Mutex::new(Held::new());
/// The title's address of its first slot; the pool's address stands before it
/// and the chain's head behind it.
static BASE: AtomicUsize = AtomicUsize::new(0);

fn held() -> MutexGuard<'static, Held> {
    HELD.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(super) fn set(base: usize) {
    BASE.store(base, Ordering::Release);
}

/// In place of the title's release of `slot`. Its callers use no result.
pub(super) extern "system" fn given(slot: usize) {
    let early = held().give(slot);
    // SAFETY: the title's own chain, set up before it handed `slot` out.
    unsafe { put_back(BASE.load(Ordering::Acquire), &early) };
}

/// The frame boundary's call.
pub fn frame(order: &dyn RetireClocks) {
    let done = held().frame(order);
    // SAFETY: as in `given`.
    unsafe { put_back(BASE.load(Ordering::Acquire), &done) };
}

/// Puts `slots` in front of the chain with one change of its head, as the
/// title's release does for one: the slot's first word names the next, then the
/// head (its high half counts the changes) names the slot.
///
/// # Safety
/// `base` is the title's place described at [`BASE`] with the chain set up, and
/// each slot is one of it that nobody owns and the chain does not hold.
unsafe fn put_back(base: usize, slots: &[usize]) {
    let (Some(&front), Some(&last)) = (slots.first(), slots.last()) else { return };
    if enginehook_telemetry::enabled() {
        slots::LIVE.fetch_sub(slots.len() as u64, Ordering::Relaxed);
    }
    // SAFETY: by contract; the slots are ours alone until the head names them.
    unsafe {
        let pool = *((base - 8) as *const usize);
        let (first, step) = (*(base as *const usize), *((pool + 0x30) as *const usize));
        let number = |slot: usize| ((slot - first) / step) as u32;
        let names = |slot: usize, next: u32| (*(slot as *const AtomicU32)).store(next, Ordering::Relaxed);
        for two in slots.windows(2) {
            names(two[0], number(two[1]));
        }
        let head = &*((base + 8) as *const AtomicU64);
        let mut was = head.load(Ordering::Acquire);
        loop {
            names(last, was as u32);
            let now = (was >> 32).wrapping_add(1) << 32 | u64::from(number(front));
            match head.compare_exchange_weak(was, now, Ordering::AcqRel, Ordering::Acquire) {
                Ok(_) => return,
                Err(other) => was = other,
            }
        }
    }
}

/// The line for the log, asked for every minute.
pub fn line() -> Option<String> {
    let held = held();
    (held.most != 0).then(|| {
        format!("texture slots given back: {} held for the card, at most {}, {} early", held.count, held.most, held.early)
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use enginehook_d3d12::resource::upload::UploadTimeline;

    use super::*;

    struct Card {
        issued: u64,
        retired: u64,
    }
    impl RetireClocks for Card {
        fn last_issued(&self) -> u64 {
            self.issued
        }
        fn completed(&self) -> u64 {
            self.retired
        }
        fn issued_all(&self) -> QueueUse {
            QueueUse::direct(self.issued)
        }
        fn completed_all(&self) -> QueueUse {
            QueueUse::direct(self.retired)
        }
        fn retired_all(&self) -> QueueUse {
            QueueUse::direct(self.retired)
        }
        fn bind_uploads(&self, _: Arc<UploadTimeline>) -> enginehook_d3d12::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn tern_a_slot_waits_for_the_frames_and_for_the_card() {
        let mut held = Held::new();
        assert!(held.give(1).is_empty() && held.give(2).is_empty());
        let mut card = Card { issued: 5, retired: 9 };
        assert!(held.frame(&card).is_empty());
        held.give(3);
        card.issued = 12;
        for _ in 1..FRAMES {
            assert!(held.frame(&card).is_empty(), "too early");
        }
        assert_eq!(held.frame(&card), [1, 2]);
        for _ in 0..9 {
            assert!(held.frame(&card).is_empty(), "the card still reads it");
        }
        card.retired = 12;
        assert_eq!(held.frame(&card), [3]);
        assert_eq!((held.count, held.most, held.early), (0, 3, 0));
    }

    #[test]
    fn tern_the_chain_does_not_run_dry_while_no_frame_ends() {
        let mut held = Held::new();
        let early: usize = (0..=MOST).map(|slot| held.give(slot).len()).sum();
        assert_eq!((early, held.count, held.early), (MOST + 1, 0, MOST as u64 + 1));
    }

    #[test]
    fn tern_slots_go_back_as_the_title_puts_them() {
        const STEP: usize = 32;
        let slots = [const { AtomicU32::new(0) }; 6 * STEP / 4];
        let mut pool = [0usize; 7];
        pool[6] = STEP;
        let slot = |n: usize| slots.as_ptr() as usize + n * STEP;
        // The pool, the first slot, the head: slot 4 is free, after 7 changes.
        let title = [pool.as_ptr() as u64, slot(0) as u64, 7 << 32 | 4].map(AtomicU64::new);
        let base = title.as_ptr() as usize + 8;
        // SAFETY: the variables above stand for the title's.
        unsafe {
            put_back(base, &[]);
            put_back(base, &[slot(2), slot(0), slot(5)]);
        }
        let word = |n: usize| slots[n * STEP / 4].load(Ordering::Relaxed);
        assert_eq!((word(2), word(0), word(5)), (0, 5, 4));
        assert_eq!(title[2].load(Ordering::Relaxed), 8 << 32 | 2);
    }
}
