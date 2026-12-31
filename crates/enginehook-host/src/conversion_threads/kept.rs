//! Holds this process to as many processors as the user gave the conversion.
//!
//! The process's default CPU sets do it: they hold for the threads that run
//! already, the graphics driver's among them, and can change at any moment.
//! Unlike an affinity mask they are no inheritance of the processes it starts,
//! and they name processors past the first 64.
//! <https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-setprocessdefaultcpusets>
//!
//! Wine has no question for them, so there the OS counts as one that does not.
//!
//! Where the OS does not take them (it is asked once, [`works`]) a phase starts
//! as many threads as the user's number, and a new number counts from the next
//! phase.

use std::sync::{Mutex, PoisonError};

/// How many [`Kept`] live. The lock also puts the changes in a row.
static HOLDERS: Mutex<usize> = Mutex::new(0);

/// While one lives the process follows the user's number; with the last one
/// gone every processor is free again. The title never starts under one.
pub struct Kept(());

/// Holds the process to the user's number from now on.
pub fn keep() -> Kept {
    let mut holders = HOLDERS.lock().unwrap_or_else(PoisonError::into_inner);
    *holders += 1;
    if *holders == 1 {
        apply(super::chosen());
    }
    Kept(())
}

impl Drop for Kept {
    fn drop(&mut self) {
        let mut holders = HOLDERS.lock().unwrap_or_else(PoisonError::into_inner);
        *holders -= 1;
        if *holders == 0 {
            apply(None);
        }
    }
}

/// The user's number changed.
pub(super) fn follow() {
    let holders = HOLDERS.lock().unwrap_or_else(PoisonError::into_inner);
    if *holders > 0 {
        apply(super::chosen());
    }
}

/// Whether the process is held to the user's number now.
pub(super) fn holds() -> bool {
    *HOLDERS.lock().unwrap_or_else(PoisonError::into_inner) > 0 && works()
}

/// A logical processor: its CPU set, and its core.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Seat {
    id: u32,
    core: (u16, u8),
}

/// `count` of `seats`, which lie core by core: whole cores spread evenly over
/// the list, so that fast and slow ones keep their part and the free ones are
/// free with both their threads.
fn pick(seats: &[Seat], count: usize) -> Vec<u32> {
    let (mut taken, mut left) = (Vec::new(), Vec::new());
    let mut seen = 0;
    for core in seats.chunk_by(|a, b| a.core == b.core) {
        seen += core.len();
        let ids = core.iter().map(|seat| seat.id);
        if seen * count / seats.len() >= taken.len() + core.len() { taken.extend(ids) } else { left.extend(ids) }
    }
    // What no whole core made up; the first processors last, where Windows
    // does its own work.
    while taken.len() < count {
        let Some(id) = left.pop() else { break };
        taken.push(id);
    }
    taken
}

#[cfg(windows)]
fn seats() -> Vec<Seat> {
    let mut seats: Vec<Seat> = crate::cpus::host_sets().unwrap_or_default().iter().map(|set| Seat { id: set.id, core: (set.group, set.cpu.core) }).collect();
    seats.sort_by_key(|seat| (seat.core, seat.id));
    seats
}

/// Asks the OS once, with every processor: the answer changes nothing.
#[cfg(windows)]
fn works() -> bool {
    static WORKS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WORKS.get_or_init(|| {
        // Wine takes them without an effect and cannot be asked what is in force.
        if question().is_none() {
            tracing::info!("conversion: this system cannot say its CPU sets for a process; the number of processors counts from the next step");
            return false;
        }
        let mut all: Vec<u32> = seats().iter().map(|seat| seat.id).collect();
        let before = in_force();
        let mut taken = set(&all).then(in_force).unwrap_or_default();
        set(&before);
        all.sort_unstable();
        taken.sort_unstable();
        let works = !all.is_empty() && taken == all;
        if !works {
            tracing::warn!("conversion: this system takes no CPU sets for a process; the number of processors counts from the next step");
        }
        works
    })
}

#[cfg(windows)]
fn apply(chosen: Option<usize>) {
    if !works() {
        return;
    }
    let ids = chosen.map(|count| pick(&seats(), count)).unwrap_or_default();
    if set(&ids) {
        tracing::info!(?chosen, processors = ids.len(), "conversion: processors it is held to (0: every one)");
    }
}

/// The process's default CPU sets; none: every processor.
#[cfg(windows)]
fn set(ids: &[u32]) -> bool {
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, SetProcessDefaultCpuSets};
    let list = if ids.is_empty() { std::ptr::null() } else { ids.as_ptr() };
    // SAFETY: this process's pseudo handle and a list of the length given.
    unsafe { SetProcessDefaultCpuSets(GetCurrentProcess(), list, ids.len() as u32) != 0 }
}

#[cfg(windows)]
type Question = unsafe extern "system" fn(windows_sys::Win32::Foundation::HANDLE, *mut u32, u32, *mut u32) -> windows_sys::core::BOOL;

/// `GetProcessDefaultCpuSets`, where the OS has it. Looked up and never linked:
/// Wine does not export it, and a call of a linked one ends the program there.
#[cfg(windows)]
fn question() -> Option<Question> {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    static AT: std::sync::OnceLock<Option<Question>> = std::sync::OnceLock::new();
    *AT.get_or_init(|| {
        // SAFETY: the name of a library that every process has, and a terminated
        // name; the signature is the documented one.
        unsafe {
            let kernel = GetModuleHandleW(windows_sys::w!("kernel32.dll"));
            let at = GetProcAddress(kernel, c"GetProcessDefaultCpuSets".as_ptr().cast())?;
            Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, Question>(at))
        }
    })
}

#[cfg(windows)]
fn in_force() -> Vec<u32> {
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let Some(question) = question() else { return Vec::new() };
    let (mut ids, mut count) = (vec![0u32; 2048], 0u32);
    // SAFETY: this process's pseudo handle and a buffer of the length given.
    let ok = unsafe { question(GetCurrentProcess(), ids.as_mut_ptr(), ids.len() as u32, &mut count) };
    ids.truncate(if ok == 0 { 0 } else { count as usize });
    ids
}

#[cfg(not(windows))]
fn works() -> bool {
    false
}

#[cfg(not(windows))]
fn apply(_: Option<usize>) {}

#[cfg(test)]
mod tests {
    use super::*;

    /// `cores` cores of `threads` threads each, numbered from 256 on.
    fn pc(cores: u8, threads: u32) -> Vec<Seat> {
        (0..cores).flat_map(|core| (0..threads).map(move |t| Seat { id: 256 + u32::from(core) * threads + t, core: (0, core) })).collect()
    }

    #[test]
    fn whole_cores_are_taken_evenly_over_the_list() {
        assert_eq!(pick(&pc(4, 2), 4), [258, 259, 262, 263]);
        assert_eq!(pick(&pc(8, 1), 2), [259, 263]);
        // Six fast cores with two threads, eight slow ones with one.
        let mut mixed = pc(6, 2);
        mixed.extend((0..8).map(|i| Seat { id: 268 + i, core: (0, 6 + i as u8) }));
        let half = pick(&mixed, 10);
        assert_eq!((half.len(), half.iter().filter(|id| **id < 268).count()), (10, 6));
    }

    #[test]
    fn any_number_is_met_and_no_processor_named_twice() {
        for seats in [pc(1, 1), pc(4, 2), pc(6, 2), pc(16, 1), pc(48, 2)] {
            for count in 1..=seats.len() {
                let mut ids = pick(&seats, count);
                ids.sort_unstable();
                ids.dedup();
                assert_eq!(ids.len(), count, "{count} of {}", seats.len());
            }
        }
        assert_eq!(pick(&pc(4, 2), 1), [263], "not the first processor");
        assert!(pick(&[], 3).is_empty());
    }

    /// The whole life in one test: the state is the process's.
    #[cfg(windows)]
    #[test]
    fn the_process_is_held_while_one_is_kept_and_free_after() {
        assert!(works() && in_force().is_empty());
        super::super::choose(Some(1));
        assert!(in_force().is_empty(), "nobody holds it yet");
        let first = keep();
        assert_eq!(in_force().len(), 1);
        let second = keep();
        let most = super::super::processors().min(3);
        super::super::choose(Some(3));
        assert_eq!(in_force().len(), most, "a new number holds at once");
        drop(first);
        assert_eq!(in_force().len(), most);
        super::super::choose(None);
        assert!(in_force().is_empty(), "automatic: every processor");
        super::super::choose(Some(1));
        drop(second);
        assert!(in_force().is_empty() && !holds());
        super::super::choose(None);
    }
}
