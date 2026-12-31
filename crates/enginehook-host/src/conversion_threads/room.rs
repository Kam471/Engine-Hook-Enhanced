//! How many driver compiles run at a time, by the memory free while they run.
//!
//! A forecast at the start does not hold: what a compile takes goes from a few
//! MiB to hundreds with the shader, what the driver keeps grows with the
//! pipelines made, and the player's other programs come and go. So the walk
//! starts with what fits now, and every compile that ends reads the free memory
//! again: one more at a time while there is room for a large one, the ended one
//! not replaced when the rest of the PC runs short. One always runs. The user's
//! number, while there is one, stands in place of the memory's.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, PoisonError};

use super::MIB;

/// Room asked for one more compile: a large shader's. The upper estimate of
/// one measurement (14 at a time, 18.5 GiB in the process); most take far less.
const ONE_MORE: u64 = 820 * MIB;

/// Memory left to the rest of the PC.
const HEADROOM: u64 = 2048 * MIB;

#[derive(Debug, PartialEq, Eq)]
struct State {
    /// Compiles that may run at a time.
    allowed: usize,
    running: usize,
    /// The most that ran at a time, for the log.
    most: usize,
}

/// Lets a pass's threads begin a compile while the memory allows it.
pub struct Room {
    state: Mutex<State>,
    ended: Condvar,
    /// The pass's threads.
    threads: usize,
    /// Reads the free memory; an OS that does not say it lets every thread run.
    free: fn() -> Option<u64>,
    /// The user's number.
    chosen: fn() -> Option<usize>,
}

/// The compiles the memory lets run at a time, while that is less than there
/// are threads for; 0: it holds nothing back.
static HELD: AtomicUsize = AtomicUsize::new(0);

/// How many compiles run at a time because the free memory lets no more.
pub fn held_by_memory() -> Option<usize> {
    Some(HELD.load(Ordering::Relaxed)).filter(|n| *n > 0)
}

/// The compiles that fit in `free` bytes at the start, at least one.
fn first(free: u64, threads: usize) -> usize {
    let fit = usize::try_from(free.saturating_sub(HEADROOM) / ONE_MORE).unwrap_or(usize::MAX);
    fit.clamp(1, threads.max(1))
}

impl State {
    /// One compile ended, and `free` bytes are available now.
    fn ended(&mut self, free: Option<u64>, threads: usize) {
        self.running -= 1;
        match free {
            Some(free) if free < HEADROOM => self.allowed = self.allowed.min(self.running).max(1),
            Some(free) if free >= HEADROOM + ONE_MORE => self.allowed = (self.allowed + 1).min(threads.max(1)),
            _ => {}
        }
    }
}

impl Room {
    /// For a pass of `threads` threads on this PC.
    pub fn new(threads: usize) -> Self {
        Self::with(threads, super::available, super::chosen)
    }

    fn with(threads: usize, free: fn() -> Option<u64>, chosen: fn() -> Option<usize>) -> Self {
        let allowed = free().map_or(threads.max(1), |free| first(free, threads));
        let room = Self { state: Mutex::new(State { allowed, running: 0, most: 0 }), ended: Condvar::new(), threads, free, chosen };
        room.tell(allowed);
        room
    }

    /// Whether the memory is what holds compiles back, for who shows it.
    fn tell(&self, allowed: usize) {
        let held = (self.chosen)().is_none() && allowed < self.threads;
        HELD.store(if held { allowed } else { 0 }, Ordering::Relaxed);
    }

    /// Runs `compile` once there is room for it.
    pub fn run<T>(&self, compile: impl FnOnce() -> T) -> T {
        {
            let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
            let mut state = self.ended.wait_while(state, |s| s.running >= (self.chosen)().unwrap_or(s.allowed)).unwrap_or_else(PoisonError::into_inner);
            state.running += 1;
            state.most = state.most.max(state.running);
        }
        // Also when `compile` panics: the others must not wait for it.
        let _running = Running(self);
        compile()
    }

    /// The compiles allowed at a time now, and the most that ran.
    pub fn figures(&self) -> (usize, usize) {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        (state.allowed, state.most)
    }
}

struct Running<'r>(&'r Room);

impl Drop for Running<'_> {
    fn drop(&mut self) {
        let free = (self.0.free)();
        let allowed = {
            let mut state = self.0.state.lock().unwrap_or_else(PoisonError::into_inner);
            state.ended(free, self.0.threads);
            state.allowed
        };
        self.0.tell(allowed);
        self.0.ended.notify_all();
    }
}

impl Drop for Room {
    fn drop(&mut self) {
        HELD.store(0, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    const GIB: u64 = 1024 * MIB;

    #[test]
    fn it_starts_with_what_fits_now() {
        assert_eq!([0, 2, 3, 8, 12, 24].map(|gib| first(gib * GIB, 14)), [1, 1, 1, 7, 12, 14]);
        assert_eq!(first(u64::MAX, 14), 14);
        assert_eq!(first(64 * GIB, 0), 1);
    }

    #[test]
    fn it_grows_while_there_is_room_and_shrinks_when_the_pc_runs_short() {
        let mut state = State { allowed: 2, running: 2, most: 2 };
        state.ended(Some(8 * GIB), 4);
        assert_eq!((state.allowed, state.running), (3, 1));
        state.running = 3;
        // Neither short nor room for a large one: as it is.
        state.ended(Some(HEADROOM), 4);
        assert_eq!((state.allowed, state.running), (3, 2));
        // Short: the ended one is not replaced.
        state.ended(Some(GIB), 4);
        assert_eq!((state.allowed, state.running), (1, 1));
        state.ended(Some(0), 4);
        assert_eq!((state.allowed, state.running), (1, 0), "one may always run");
        state.running = 1;
        state.allowed = 4;
        state.ended(Some(64 * GIB), 4);
        assert_eq!(state.allowed, 4, "never more than the threads");
    }

    /// Runs 200 compiles on 8 threads; the most that ran at a time.
    fn most(room: &Room) -> usize {
        let (next, done) = (AtomicUsize::new(0), AtomicUsize::new(0));
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    while next.fetch_add(1, Ordering::Relaxed) < 200 {
                        room.run(|| {
                            std::thread::yield_now();
                            done.fetch_add(1, Ordering::Relaxed)
                        });
                    }
                });
            }
        });
        assert_eq!(done.into_inner(), 200, "every compile ran");
        room.figures().1
    }

    #[test]
    fn a_pc_without_memory_compiles_one_at_a_time_and_ends() {
        assert_eq!(most(&Room::with(8, || Some(0), || None)), 1);
    }

    #[test]
    fn the_users_number_stands_in_place_of_the_memorys() {
        assert!(most(&Room::with(8, || Some(0), || Some(3))) <= 3);
        // It can change while compiles wait.
        static NUMBER: AtomicUsize = AtomicUsize::new(1);
        let room = Room::with(8, || Some(0), || Some(NUMBER.load(Ordering::Relaxed)));
        assert_eq!(most(&room), 1);
        NUMBER.store(8, Ordering::Relaxed);
        let both = std::sync::Barrier::new(2);
        std::thread::scope(|scope| {
            let (both, room) = (&both, &room);
            // Neither ends before the other runs.
            for _ in 0..2 {
                scope.spawn(move || room.run(|| both.wait()));
            }
        });
        assert_eq!(room.figures().1, 2);
    }

    #[test]
    fn without_a_reading_every_thread_may_run() {
        assert_eq!(Room::with(8, || None, || None).figures().0, 8);
        assert!(most(&Room::with(8, || Some(64 * GIB), || None)) <= 8);
    }

    #[test]
    fn a_compile_that_panics_gives_its_place_back() {
        let room = Room::with(1, || None, || None);
        let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| room.run(|| panic!("a compile that panics"))));
        assert!(ended.is_err());
        assert_eq!(room.run(|| 7), 7);
    }
}
