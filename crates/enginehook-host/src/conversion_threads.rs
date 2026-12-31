//! How many threads the conversion before play uses (the first start's
//! window, `enginehook prewarm`, `enginehook precompile`): one rule for every
//! phase, from the processors and the user's `conversion_threads` ([`count`],
//! pure; [`now`] reads the host).
//!
//! - **The user's number** is how many processors every phase may use, at most
//!   those there are. It is not lowered for memory: the user may know better.
//!   It can change while a phase runs, on the page that shows the conversion:
//!   while a [`Kept`] lives, the process is held to that many processors
//!   ([`mod@kept`]) and a phase starts its automatic threads, so that both less
//!   and more hold at once.
//! - **Automatic, processors**: some stay free on a small PC ([`free`]). A
//!   large one keeps the counts the conversion was measured with; every
//!   worker runs below normal priority, so the desktop goes first there too.
//! - **Automatic, memory**: only the driver compiles are bounded, while they
//!   run and by the memory free at that moment ([`Room`]). The other phases
//!   have no measured cost per worker, so no bound is claimed for them.
//!
//! Never zero.

use std::sync::atomic::{AtomicUsize, Ordering};

mod kept;
mod room;

pub use kept::{Kept, keep};
pub use room::{Room, held_by_memory};

const MIB: u64 = 1 << 20;

/// Up to this many logical processors a PC is small ([`free`]).
const SMALL: usize = 8;
/// From this many on, our own work takes every processor, as measured.
const LARGE: usize = 16;

/// A phase of the conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Our own work: archive pieces, textures, shader translation.
    Own,
    /// The driver's compiles of the listed pipelines. Their threads ask
    /// [`Room`] before each one.
    Pipelines,
}

/// Processors `phase` leaves free on a PC with `logical` of them, never more
/// than half.
fn free(phase: Phase, logical: usize) -> usize {
    let free = match phase {
        Phase::Own if logical >= LARGE => 0,
        Phase::Own => 2,
        Phase::Pipelines if logical <= SMALL => 3,
        Phase::Pipelines => 2,
    };
    free.min(logical / 2)
}

/// The threads of `phase` on a PC with `logical` processors; `chosen` is the
/// user's number (`None`: automatic). At least one.
pub fn count(phase: Phase, logical: usize, chosen: Option<usize>) -> usize {
    let logical = logical.max(1);
    match chosen {
        Some(chosen) => chosen.clamp(1, logical),
        None => logical - free(phase, logical),
    }
}

/// The user's number; 0: automatic.
static CHOSEN: AtomicUsize = AtomicUsize::new(0);

/// Takes the user's number (`None`: automatic): from the settings before the
/// first phase, or from the page that shows the conversion, at any moment.
pub fn choose(threads: Option<usize>) {
    CHOSEN.store(threads.unwrap_or(0), Ordering::Relaxed);
    kept::follow();
}

/// The user's number; `None`: automatic.
pub fn chosen() -> Option<usize> {
    Some(CHOSEN.load(Ordering::Relaxed)).filter(|&n| n > 0)
}

/// The logical processors of this PC.
pub fn processors() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

/// How many processors `phase` may use now: the user's number, or as many as
/// it has threads.
pub fn usable(phase: Phase) -> usize {
    count(phase, processors(), chosen())
}

/// The threads `phase` starts on a PC with `logical` processors. `held`: the
/// process is held to the user's number, so there are enough threads for a
/// larger one too.
fn started(phase: Phase, logical: usize, chosen: Option<usize>, held: bool) -> usize {
    let threads = count(phase, logical, chosen);
    if held { threads.max(count(phase, logical, None)) } else { threads }
}

/// The threads `phase` starts on this PC, now.
pub fn now(phase: Phase) -> usize {
    let (logical, chosen) = (processors(), chosen());
    let threads = started(phase, logical, chosen, kept::holds());
    let available_mib = available().map(|bytes| bytes / MIB);
    tracing::info!(?phase, threads, ?chosen, logical, ?available_mib, "conversion: threads");
    threads
}

/// The memory free for this process now: the physical memory available, or
/// what is left of the commit limit when that is less (a small page file).
#[cfg(windows)]
fn available() -> Option<u64> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: a structure of the length it states, written by the call.
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    (ok != 0).then(|| status.ullAvailPhys.min(status.ullAvailPageFile))
}

#[cfg(not(windows))]
fn available() -> Option<u64> {
    None
}

#[cfg(test)]
#[path = "conversion_threads_tests.rs"]
mod tests;
