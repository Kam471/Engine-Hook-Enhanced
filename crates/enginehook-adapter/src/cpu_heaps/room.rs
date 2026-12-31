//! Room in the title's main heap.
//!
//! The title gives its main heap 1,172 MiB on the console it finds here and stops
//! with an `int3` when a block no longer fits. A player's game did after 38
//! minutes of play. Here it is given more; and how full it is stands in the log
//! every minute, so that a heap that only ever grows (something is never freed,
//! and more room only puts the end off) can be told from one that is merely busy.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

/// The heap commits all of it as the title starts. A PC with less left than this
/// (RAM and page file) keeps the title's size: the game itself needs the rest.
const LEFT_LEAST: u64 = 16 << 30;

/// Whether the title's `own` size may become `size`: larger, in the whole steps
/// of 4 MiB the title's sizes have, and below 2 GiB, so that no size in a block's
/// header (32 bits) changes its sign.
pub(super) fn may_be(own: u64, size: u64) -> bool {
    size > own && size < 1 << 31 && size.is_multiple_of(4 << 20)
}

fn enough(left: u64) -> bool {
    left >= LEFT_LEAST
}

/// Whether this PC has the room for the larger heap.
pub(super) fn there_is() -> bool {
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: a live structure that says its own size.
    let told = unsafe { GlobalMemoryStatusEx(&mut status) } != 0;
    let there = told && enough(status.ullAvailPageFile);
    if !there {
        tracing::warn!(
            left_mib = status.ullAvailPageFile >> 20,
            "the title's main heap keeps its own size: too little RAM and page file is left. A long session may end with it full; a larger page file helps"
        );
    }
    there
}

/// The heaps' objects in the title's image: slot 0's and slot 5's.
static HEAPS: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];
const NAMES: [&str; 2] = ["main", "second"];

pub(super) fn set_heaps(at: [usize; 2]) {
    HEAPS.iter().zip(at).for_each(|(heap, at)| heap.store(at, Relaxed));
}

/// In a heap's object: its size, the bytes in blocks, and the fewest that were
/// ever free.
const SIZE: usize = 0x1230;
const USED: usize = 0x1238;
const LEAST_FREE: usize = 0x1248;

/// How full a heap is, in bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fill {
    pub size: u64,
    pub used: u64,
    pub most: u64,
}

/// `words`: size, used and fewest free, as an object says them; `None` where they
/// do not fit together (the title has not made the heap yet).
fn fill([size, used, least_free]: [u64; 3]) -> Option<Fill> {
    (size != 0 && used <= size && least_free <= size).then(|| Fill { size, used, most: (size - least_free).max(used) })
}

/// The heaps' fill now, without their lock: figures for a log.
pub fn fills() -> [Option<Fill>; 2] {
    std::array::from_fn(|i| {
        let at = HEAPS[i].load(Relaxed);
        // SAFETY: a static object of the mapped image, which outlives the title.
        let word = |field: usize| unsafe { ((at + field) as *const u64).read_volatile() };
        (at != 0).then(|| fill([word(SIZE), word(USED), word(LEAST_FREE)])).flatten()
    })
}

/// So full, in percent, is worth a warning.
const FULL: u64 = 90;

fn text(fills: [Option<Fill>; 2]) -> Option<String> {
    let mib = |bytes: u64| bytes >> 20;
    let each: Vec<String> = NAMES
        .iter()
        .zip(fills)
        .filter_map(|(name, fill)| fill.map(|f| format!("{name} {} of {} MiB used, at most {}", mib(f.used), mib(f.size), mib(f.most))))
        .collect();
    (!each.is_empty()).then(|| format!("title heaps: {}", each.join("; ")))
}

/// The line for the log, asked for every minute.
pub fn line() -> Option<String> {
    static WARNED: AtomicBool = AtomicBool::new(false);
    let now = fills();
    for (name, fill) in NAMES.iter().zip(now) {
        if fill.is_some_and(|f| f.used * 100 >= f.size * FULL) && !WARNED.swap(true, Relaxed) {
            tracing::warn!("the title's {name} heap is nearly full: the title stops when it is ({fill:?})");
        }
    }
    text(now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tern_the_larger_size_is_one_the_title_can_count() {
        let own = 0x4940_0000;
        assert!(may_be(own, 0x7C00_0000));
        for not in [own, own - (4 << 20), 0x8000_0000, 0x7C00_1000] {
            assert!(!may_be(own, not), "{not:#x}");
        }
    }

    #[test]
    fn tern_a_small_page_file_keeps_the_titles_size() {
        assert!(enough(28 << 30));
        assert!(!enough(9 << 30));
    }

    #[test]
    fn tern_a_heaps_fill_is_told_once_there_is_one() {
        assert_eq!(fill([0; 3]), None);
        assert_eq!(fill([100, 101, 0]), None, "read while it changes");
        let full = fill([1172 << 20, 900 << 20, 100 << 20]).unwrap();
        assert_eq!(full.most >> 20, 1072);
        assert_eq!(text([Some(full), None]).unwrap(), "title heaps: main 900 of 1172 MiB used, at most 1072");
        assert_eq!(text([None, None]), None);
    }
}
