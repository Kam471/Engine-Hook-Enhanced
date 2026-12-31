//! Entries of a finished store packed another way, in the same store: each is read
//! and compared with its checksum, turned by the caller and superseded under its own
//! key, for the same original. The kinds of the entries are the only record of how far
//! it is, so a pass goes on where the last one ended.
//!
//! **The store is whole after every end**, a stop, a full disk or a refusal too: the
//! writer's checkpoint has taken the final manifest's place meanwhile ([`super::reuse`]),
//! and play opens no such store. So each end writes the final manifest, after a refusal
//! of the writer in a second session, which goes on from the checkpoint. Only a process
//! that dies leaves the store unfinished: the next session for writing reads every
//! payload first ([`super::recheck`]).
//!
//! **A damaged entry**, one that differs from its checksum, leaves the store, and the
//! caller is told before the first does: whoever makes it again must not take the store for
//! complete. Bytes that cannot be read, or that the caller cannot turn, are no damage: they
//! stop the pass, or an unplugged drive or a codec that fails would empty the store.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

use enginehook_contract::progress::{Signal, note};
use enginehook_contract::refusal::Refusal;
use parking_lot::Mutex;

use super::room::free_space;
use super::{AssetStore, CHECKPOINT, MANIFEST, MANIFEST_COPY, Opening, Pace, load, read_exact_at};
use crate::checksum::checksum;
use crate::index::{Entry, Place};
use crate::key::Key;
use crate::manifest::Identity;
use crate::refusals::{CACHE_DISK_FULL, CACHE_IO, CACHE_STORE_CORRUPT, CACHE_WRITER_STOPPED};
use crate::table::Table;

/// The pass was asked to stop; what it turned is in the store.
pub const REWRITE_STOPPED: Refusal = Refusal::new("cache-rewrite-stopped");
/// A worker of the pass panicked: a bug.
const PANICKED: Refusal = Refusal::new("cache-rewrite-panicked");

/// Entries of some kinds in a store, and what they take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub entries: u64,
    pub stored: u64,
    pub raw: u64,
    /// The entries of every kind.
    pub all: u64,
    /// See [`AssetStore::stamped`].
    pub stamped: bool,
}

impl Tally {
    fn of(table: &Table, wanted: &dyn Fn(u8) -> bool) -> Self {
        let mut tally = Self { all: table.len() as u64, stamped: table.is_stamped(), ..Self::default() };
        table.iter().filter(|(_, e)| wanted(e.kind)).for_each(|(_, e)| tally.add(&e));
        tally
    }

    fn add(&mut self, entry: &Entry) {
        self.entries += 1;
        self.stored += u64::from(entry.stored_len);
        self.raw += u64::from(entry.raw_len);
    }

    /// Free bytes a pass over them needs before it starts, when their stored bytes
    /// become `percent` of what they are ([`AssetStore::room_for`]).
    pub fn needs(&self, percent: u64) -> u64 {
        if self.entries == 0 { 0 } else { AssetStore::room_for(self.becomes(percent), self.stored, self.all) }
    }

    /// Bytes the store has grown by after that pass.
    pub fn grows(&self, percent: u64) -> u64 {
        self.becomes(percent).saturating_sub(self.stored)
    }

    fn becomes(&self, percent: u64) -> u64 {
        self.stored / 100 * percent
    }
}

/// How a pass goes.
pub struct Rewrite<'a> {
    /// The kinds of the entries to turn.
    pub wanted: &'a (dyn Fn(u8) -> bool + Sync),
    /// About what their stored bytes become, in percent: only for the room it needs.
    pub percent: u64,
    pub threads: usize,
    /// Set: the entries in hand are finished and the pass ends as [`REWRITE_STOPPED`].
    pub stop: &'a AtomicBool,
    /// Unpacked bytes done and of all to do.
    pub progress: &'a (dyn Fn(u64, u64) + Sync),
    /// Called on each worker first.
    pub worker: &'a (dyn Fn() + Sync),
    /// Called once, before the first damaged entry leaves the store.
    pub damaged: &'a (dyn Fn() -> Result<(), Refusal> + Sync),
}

/// What a pass did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rewritten {
    pub entries: u64,
    pub raw: u64,
    /// Their stored bytes before and now.
    pub before: u64,
    pub after: u64,
    /// Entries that differed from their checksum.
    pub damaged: u64,
    /// Bytes free and needed, when they were too few to begin.
    pub no_room: Option<(u64, u64)>,
    /// Why it ended before the last entry.
    pub ended: Option<Refusal>,
}

/// What each worker of a pass adds to.
#[derive(Default)]
struct Sums {
    entries: AtomicU64,
    raw: AtomicU64,
    before: AtomicU64,
    after: AtomicU64,
    damaged: AtomicU64,
    /// Unpacked bytes of what is behind, damaged ones too.
    done: AtomicU64,
}

impl AssetStore {
    /// The entries of the `wanted` kinds in the store in `dir`, by its newest manifest: a
    /// session that did not end is no reason to know nothing. No lock and no change: for
    /// who only looks, or before the store is opened.
    pub fn tally(dir: &Path, wanted: &dyn Fn(u8) -> bool) -> Result<Tally, Refusal> {
        let mut newest = Table::empty();
        for name in [MANIFEST, MANIFEST_COPY, CHECKPOINT] {
            if name == MANIFEST_COPY && newest.is_final() {
                continue;
            }
            match load(&dir.join(name)) {
                Ok(Some(table)) if table.data_len() > newest.data_len() => newest = table,
                Ok(_) => {}
                Err(damaged) if damaged == CACHE_STORE_CORRUPT => {}
                Err(refusal) => return Err(refusal),
            }
        }
        Ok(Tally::of(&newest, wanted))
    }

    /// Turns every entry of the wanted kinds of the store (see the module). `turn` makes one
    /// for each worker what turns an entry's stored bytes, already compared with their
    /// checksum, into its new kind and bytes. The unpacked length stays. `on` as in
    /// [`Self::open_write_with`].
    ///
    /// `Err`: nothing of the store could be opened, or it could not be finished. What ended
    /// the pass itself is in the answer, and the store is whole.
    pub fn rewrite<T>(root: &Path, kind: &str, identity: &Identity, how: &Rewrite<'_>, turn: impl Fn() -> Result<T, Refusal> + Sync, on: &dyn Fn(Opening)) -> Result<Rewritten, Refusal>
    where
        T: FnMut(Place, &[u8]) -> Result<(u8, Vec<u8>), Refusal>,
    {
        Self::rewrite_at(root, kind, identity, how, turn, on, Pace::default())
    }

    fn rewrite_at<T>(root: &Path, kind: &str, identity: &Identity, how: &Rewrite<'_>, turn: impl Fn() -> Result<T, Refusal> + Sync, on: &dyn Fn(Opening), pace: Pace) -> Result<Rewritten, Refusal>
    where
        T: FnMut(Place, &[u8]) -> Result<(u8, Vec<u8>), Refusal>,
    {
        let open = || -> Result<Self, Refusal> {
            let store = Self::open_write_at(root, kind, identity, on, pace)?;
            if store.damaged() != 0 {
                (how.damaged)()?;
            }
            Ok(store)
        };
        let store = open()?;
        let table = store.shared.base.whole()?;
        let mut found: Vec<(Key, Entry)> = table.iter().filter(|(_, e)| (how.wanted)(e.kind)).collect();
        let tally = Tally::of(table, how.wanted);
        let needs = tally.needs(how.percent);
        let mut done = Rewritten::default();
        let sums = Sums::default();
        match free_space(&store.dir) {
            Ok(free) if free < needs => (done.no_room, done.ended) = (Some((free, needs)), Some(CACHE_DISK_FULL)),
            _ => {
                // In the order of the file: the bytes that die lie together, and are used again.
                found.sort_unstable_by_key(|(_, e)| e.offset);
                done.ended = store.turn_all(&found, tally.raw, how, &turn, &sums);
            }
        }
        [done.entries, done.raw, done.before, done.after, done.damaged] = [sums.entries, sums.raw, sums.before, sums.after, sums.damaged].map(AtomicU64::into_inner);
        if done.entries + done.damaged == 0 && store.failed().is_none() && Self::finished(root, kind, identity) {
            return Ok(done);
        }
        let finished = store.finish();
        drop(store);
        if let Err(refusal) = finished {
            // The writer stopped by itself: another session goes on from its checkpoint.
            done.ended.get_or_insert(refusal);
            open()?.finish()?;
        }
        Ok(done)
    }

    /// Why it ended early.
    fn turn_all<T>(&self, found: &[(Key, Entry)], total: u64, how: &Rewrite<'_>, turn: &(impl Fn() -> Result<T, Refusal> + Sync), sums: &Sums) -> Option<Refusal>
    where
        T: FnMut(Place, &[u8]) -> Result<(u8, Vec<u8>), Refusal>,
    {
        (how.progress)(0, total);
        let (next, ended, told) = (AtomicUsize::new(0), Mutex::new(None), Mutex::new(false));
        let work = || -> Result<(), Refusal> {
            (how.worker)();
            let mut turn = turn()?;
            let mut stored = Vec::new();
            while !how.stop.load(Ordering::Relaxed) && ended.lock().is_none() {
                let Some(&(key, entry)) = found.get(next.fetch_add(1, Ordering::Relaxed)) else { return Ok(()) };
                if self.sound(&entry, &mut stored)? {
                    let (kind, bytes) = turn(entry.into(), &stored)?;
                    let after = bytes.len() as u64;
                    self.put_replace_wait(entry.owner, key, kind, entry.raw_len, bytes)?;
                    for (sum, more) in [(&sums.entries, 1), (&sums.raw, u64::from(entry.raw_len)), (&sums.before, u64::from(entry.stored_len)), (&sums.after, after)] {
                        sum.fetch_add(more, Ordering::Relaxed);
                    }
                } else {
                    let mut told = told.lock();
                    if !*told {
                        (how.damaged)()?;
                        *told = true;
                    }
                    drop(told);
                    tracing::warn!(offset = entry.offset, stored = entry.stored_len, kind = entry.kind, "cache: a damaged entry left the store: it is made again");
                    self.drop_wait(key)?;
                    sums.damaged.fetch_add(1, Ordering::Relaxed);
                }
                note(Signal::Convert);
                (how.progress)(sums.done.fetch_add(u64::from(entry.raw_len), Ordering::Relaxed) + u64::from(entry.raw_len), total);
            }
            Ok(())
        };
        let guarded = || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or(Err(PANICKED));
            if let Err(refusal) = result {
                ended.lock().get_or_insert(refusal);
            }
        };
        std::thread::scope(|scope| (0..how.threads.max(1)).for_each(|_| _ = scope.spawn(guarded)));
        // What the writer itself stopped at says more than that it is gone.
        let ended = ended.into_inner().map(|r| if r == CACHE_WRITER_STOPPED { self.failed().unwrap_or(r) } else { r });
        ended.or_else(|| (next.into_inner() < found.len()).then_some(REWRITE_STOPPED))
    }

    /// Reads the stored bytes of `entry`; whether they are the ones that were stored. A
    /// checksum that differs is asked twice.
    fn sound(&self, entry: &Entry, out: &mut Vec<u8>) -> Result<bool, Refusal> {
        let file = self.data.as_ref().ok_or(CACHE_IO)?;
        out.clear();
        enginehook_telemetry::zeroed!(STORE_READ, entry.stored_len, out.resize(entry.stored_len as usize, 0));
        for _ in 0..2 {
            read_exact_at(file, out, entry.offset)?;
            if checksum(out) == entry.checksum {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[cfg(test)]
#[path = "rewrite/tests.rs"]
mod tests;
