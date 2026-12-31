//! How full the two pools are and the highest count seen, for the log of
//! every build. Read once a second on the memory watcher's thread: six small
//! reads of the title's own memory, nothing on a title thread. A peak shorter than
//! the second between two readings can be missed; the stop reads again.

use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

use super::Pool;

/// From this share of its places, in percent, the log warns of a pool.
const NEARLY_FULL: u64 = 90;

/// One reading of a pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Count {
    pub used: u32,
    pub places: u32,
}

impl Count {
    fn nearly_full(self) -> bool {
        u64::from(self.used) * 100 >= u64::from(self.places) * NEARLY_FULL
    }
}

/// `N` bytes at `at`; `None` where nothing is mapped: the title frees its
/// pools when it ends, on a thread of its own.
fn ask<const N: usize>(at: usize) -> Option<[u8; N]> {
    let (mut into, mut got) = ([0u8; N], 0usize);
    // SAFETY: the system checks the source; the destination is `into`, N long.
    let read = unsafe { ReadProcessMemory(GetCurrentProcess(), at as *const _, into.as_mut_ptr().cast(), N, &mut got) };
    (read != 0 && got == N).then_some(into)
}

/// Where a pool is, and what was seen of it.
pub(super) struct Mark {
    /// Address of the title's pointer to the pool; 0 before the install.
    pointer: AtomicUsize,
    places_at: AtomicUsize,
    used_at: AtomicUsize,
    most: AtomicU32,
    warned: AtomicBool,
}

static MARKS: [Mark; Pool::ALL.len()] = [const { Mark::new() }; Pool::ALL.len()];

impl Mark {
    pub(super) const fn new() -> Self {
        Self {
            pointer: AtomicUsize::new(0),
            places_at: AtomicUsize::new(0),
            used_at: AtomicUsize::new(0),
            most: AtomicU32::new(0),
            warned: AtomicBool::new(false),
        }
    }

    /// Takes the address of the title's pointer and the offsets of the counts.
    pub(super) fn watch(&self, pointer: usize, places_at: usize, used_at: usize) {
        self.places_at.store(places_at, Ordering::Relaxed);
        self.used_at.store(used_at, Ordering::Relaxed);
        self.pointer.store(pointer, Ordering::Release);
    }

    /// The pool as it is now; `None` while the title has none.
    pub(super) fn read(&self) -> Option<Count> {
        let pool = usize::from_ne_bytes(ask(self.pointer.load(Ordering::Acquire))?);
        let at = |offset: &AtomicUsize| Some(u32::from_ne_bytes(ask(pool.checked_add(offset.load(Ordering::Relaxed))?)?));
        let count = Count { used: at(&self.used_at)?, places: at(&self.places_at)? };
        if pool == 0 || count.used > count.places || count.places == 0 {
            return None;
        }
        self.most.fetch_max(count.used, Ordering::Relaxed);
        Some(count)
    }

    pub(super) fn most(&self) -> u32 {
        self.most.load(Ordering::Relaxed)
    }

    /// One reading, and the warning when the pool is nearly full: once.
    pub(super) fn sample(&self, pool: Pool) -> Option<String> {
        let count = self.read().filter(|count| count.nearly_full())?;
        (!self.warned.swap(true, Ordering::Relaxed)).then(|| {
            format!(
                "the game has a fixed number of places for its {}, and {} of {} are taken; with none left it stops ({}). \
                 Lower draw and texture distances take fewer; told once",
                pool.text(),
                count.used,
                count.places,
                super::POOL_FULL.name()
            )
        })
    }
}

pub(super) fn watch(pool: Pool, pointer: usize, places_at: usize, used_at: usize) {
    MARKS[pool as usize].watch(pointer, places_at, used_at);
}

/// The pool now and its highest count seen.
pub(super) fn of(pool: Pool) -> (Option<Count>, u32) {
    let mark = &MARKS[pool as usize];
    (mark.read(), mark.most())
}

/// Reads both pools; called once a second by the memory watcher.
pub fn sample() {
    for pool in Pool::ALL {
        if let Some(text) = MARKS[pool as usize].sample(pool) {
            enginehook_contract::elog!(perf, warn, "{text}");
        }
    }
}

/// The line of the minute and of every stop; `None` before the title made a
/// pool.
pub fn line() -> Option<String> {
    render(Pool::ALL.map(|pool| (pool, of(pool))))
}

pub(super) fn render(pools: [(Pool, (Option<Count>, u32)); Pool::ALL.len()]) -> Option<String> {
    let mut out = String::new();
    for (pool, (count, most)) in pools {
        let Some(Count { used, places }) = count else { continue };
        let lead = if out.is_empty() { "the game's fixed pools:" } else { "," };
        let _ = write!(out, "{lead} {} {used} of {places} (most {most})", pool.text());
    }
    (!out.is_empty()).then_some(out)
}
