//! What the preparation uses of this PC now, and what holds its speed back:
//! measured in the process that does the work, never told from the kind of step.
//!
//! - **Processors**: the processor time the process took, against the
//!   processors it may use (`enginehook_host::conversion_threads`). Threads that
//!   use nearly all of them wait for nothing else.
//! - **Disk**: how much of the time the drives of the game and of the converted
//!   data had something to do, and what they moved, from the drives' own
//!   counters (`IOCTL_DISK_PERFORMANCE`: no rights and no work of the disk).
//! - **Memory**: the driver's compiles that wait for free memory
//!   (`conversion_threads::Room` says so itself).
//! - **Other programs**: the whole PC's processors are busy and ours is not the
//!   reason.
//!
//! What is left has no name here, and the page says just that. The idea is that
//! of Linux's pressure stall information: ask what the work waits for, not how
//! busy a part is (<https://docs.kernel.org/accounting/psi.html>).
//!
//! A look is taken when somebody asks for the figures, once a second at most.
//! No thread and nothing in the work itself is there for it.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use enginehook_host::conversion_threads::{self, Phase};

mod counters;

use counters::{Drive, DriveCounters};

/// Between two looks, and how long the figures look back.
const EVERY: Duration = Duration::from_secs(1);
const BACK: usize = 5;

/// From this part of its time on, a thing is in use nearly always: percent.
const FULL: u64 = 85;
/// The whole PC's processors, for other programs to be the reason.
const PC_FULL: u64 = 95;
/// Both the processors and a disk at half of their time or more: in turn.
const HALF: u64 = 50;

/// What holds the speed back now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Limit {
    Processor,
    Disk,
    /// The free memory lets this many shaders compile at a time.
    Memory(u16),
    /// Other programs have the processors.
    Programs,
    /// The processors and the disk, in turn.
    Both,
    /// None of these.
    Other,
}

/// A drive in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Disk {
    /// `None`: the drive has no letter.
    pub(crate) letter: Option<char>,
    /// The part of the time it had something to do, percent.
    pub(crate) busy: u8,
    /// Bytes a second, of every program.
    pub(crate) read: u64,
    pub(crate) written: u64,
}

/// The figures of the last seconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Load {
    /// Processors in use, in tenths, and how many may be.
    pub(crate) used: u32,
    pub(crate) usable: u32,
    /// The busiest drive of the work; `None`: no drive says it.
    pub(crate) disk: Option<Disk>,
    pub(crate) limit: Limit,
}

/// The counters at one moment. Times in units of 100 ns.
#[derive(Clone, Debug)]
struct Look {
    at: Instant,
    /// Processor time of this process.
    ours: u64,
    /// Processor time of the whole PC: idle, and in all.
    idle: u64,
    all: u64,
    drives: Vec<Option<DriveCounters>>,
}

/// `part` of `whole`, percent.
fn percent(part: u64, whole: u64) -> u64 {
    if whole == 0 { 0 } else { (u128::from(part) * 100 / u128::from(whole)).min(100) as u64 }
}

/// What the work did between two looks.
fn between(from: &Look, to: &Look, letters: &[Option<char>], usable: usize, held: Option<usize>) -> Option<Load> {
    let time = u64::try_from(to.at.duration_since(from.at).as_nanos() / 100).ok().filter(|t| *t > 0)?;
    let ours = to.ours.saturating_sub(from.ours);
    let usable = usable.max(1) as u64;
    let mine = percent(ours, time * usable);
    let all = to.all.saturating_sub(from.all);
    let pc = percent(all.saturating_sub(to.idle.saturating_sub(from.idle)), all);
    let a_second = |bytes: u64| (u128::from(bytes) * 10_000_000 / u128::from(time)) as u64;
    let disk = from.drives.iter().zip(&to.drives).zip(letters).filter_map(|((from, to), letter)| {
        let (from, to) = (from.as_ref()?, to.as_ref()?);
        let asked = to.asked.checked_sub(from.asked).filter(|t| *t > 0)?;
        Some(Disk {
            letter: *letter,
            busy: percent(asked.saturating_sub(to.idle.saturating_sub(from.idle)), asked) as u8,
            read: a_second(to.read.saturating_sub(from.read)),
            written: a_second(to.written.saturating_sub(from.written)),
        })
    });
    let disk = disk.max_by_key(|disk| disk.busy);
    let busy = disk.map_or(0, |disk| u64::from(disk.busy));
    let limit = if mine >= FULL {
        Limit::Processor
    } else if pc >= PC_FULL {
        Limit::Programs
    } else if busy >= FULL {
        Limit::Disk
    } else if let Some(held) = held {
        Limit::Memory(held.min(usize::from(u16::MAX)) as u16)
    } else if mine >= HALF && busy >= HALF {
        Limit::Both
    } else {
        Limit::Other
    };
    Some(Load { used: (ours * 10 / time) as u32, usable: usable as u32, disk, limit })
}

#[derive(Default)]
struct State {
    drives: Vec<Drive>,
    looks: VecDeque<Look>,
    /// What the looks were taken under: another number starts them again.
    usable: usize,
    now: Option<Load>,
    /// The work is another process's, which sends its figures.
    theirs: bool,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    f(STATE.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default())
}

/// The folders of the work: the drives they are on are looked at.
pub(crate) fn folders(folders: &[&Path]) {
    let mut drives: Vec<Drive> = Vec::new();
    for drive in folders.iter().filter_map(|folder| Drive::of(folder)) {
        if drives.iter().all(|have| have.name != drive.name) {
            drives.push(drive);
        }
    }
    with(|state| (state.drives, state.looks) = (drives, VecDeque::new()));
}

/// The figures now; `None`: not measured yet. `pipelines`: the step is the
/// driver's compiles.
pub(crate) fn now(pipelines: bool) -> Option<Load> {
    let phase = if pipelines { Phase::Pipelines } else { Phase::Own };
    with(|state| {
        if state.theirs {
            return state.now;
        }
        let usable = conversion_threads::usable(phase);
        if state.usable != usable {
            (state.usable, state.looks, state.now) = (usable, VecDeque::new(), None);
        }
        if state.looks.back().is_some_and(|last| last.at.elapsed() < EVERY) {
            return state.now;
        }
        let look = counters::look(&state.drives)?;
        state.looks.push_back(look);
        if state.looks.len() > BACK {
            state.looks.pop_front();
        }
        let letters: Vec<_> = state.drives.iter().map(|drive| drive.letter).collect();
        if let (Some(from), Some(to)) = (state.looks.front(), state.looks.back()) {
            state.now = between(from, to, &letters, usable, conversion_threads::held_by_memory());
        }
        state.now
    })
}

/// Another process does the work: these are its figures.
pub(crate) fn theirs(load: Option<Load>) {
    with(|state| (state.theirs, state.now) = (true, load));
}

/// This process does the work from here on.
pub(crate) fn ours() {
    with(|state| (state.theirs, state.now, state.looks) = (false, None, VecDeque::new()));
}

#[cfg(test)]
mod tests;
