//! What the title's structures are by size and how they come and go, for the
//! minute's memory line.
//!
//! A structure is named by its address in the title's own records, so it
//! stays where it was made, and a block of the structure pools goes back to
//! Windows only when the last structure in it does. How much those blocks hold
//! for nothing depends on what is in them: how large the structures are, how
//! many are made a minute, which ones the title builds again in place and
//! which it only streams in. The line says that; nothing here decides anything.

use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};

/// The line parts the bottom-level structures by size: up to each of these
/// bytes, and larger. The first is the largest request of the small blocks,
/// the last a quarter of a medium block.
const BOUNDS: [u64; 4] = [256 << 10, 1 << 20, 4 << 20, 16 << 20];
const NAMES: [&str; 5] = ["up to 256 KiB", "to 1 MiB", "to 4 MiB", "to 16 MiB", "larger"];

fn part(size: u64) -> usize {
    BOUNDS.iter().position(|&bound| size <= bound).unwrap_or(BOUNDS.len())
}

/// Structures and their bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Sum {
    count: u64,
    bytes: u64,
}

impl Sum {
    const NONE: Self = Self { count: 0, bytes: 0 };

    fn add(&mut self, size: u64) {
        *self = Self { count: self.count + 1, bytes: self.bytes + size };
    }

    fn sub(&mut self, size: u64) {
        *self = Self { count: self.count.saturating_sub(1), bytes: self.bytes.saturating_sub(size) };
    }
}

/// What a node was when the title freed it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Was {
    pub top: bool,
    pub size: u64,
    pub streamed: bool,
    pub refits: bool,
}

/// The published nodes by size; kept under the nodes' own lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Tally {
    live: [Sum; 5],
    made: [u64; 5],
    /// Streamed structures, built once from the stream's geometry at the
    /// prebuild's size, and how many were booked since the last line.
    streamed: Sum,
    streamed_made: u64,
    /// Structures built so that the title can build them again in place.
    refits: Sum,
    tops: Sum,
}

impl Tally {
    pub(super) const fn new() -> Self {
        Self { live: [Sum::NONE; 5], made: [0; 5], streamed: Sum::NONE, streamed_made: 0, refits: Sum::NONE, tops: Sum::NONE }
    }

    pub(super) fn made(&mut self, top: bool, size: u64) {
        if top {
            self.tops.add(size);
        } else {
            self.live[part(size)].add(size);
            self.made[part(size)] += 1;
        }
    }

    pub(super) fn streamed(&mut self, size: u64) {
        self.streamed.add(size);
        self.streamed_made += 1;
    }

    pub(super) fn refits(&mut self, size: u64) {
        self.refits.add(size);
    }

    pub(super) fn gone(&mut self, was: Was) {
        if was.top {
            return self.tops.sub(was.size);
        }
        self.live[part(was.size)].sub(was.size);
        if was.streamed {
            self.streamed.sub(was.size);
        }
        if was.refits {
            self.refits.sub(was.size);
        }
    }

    /// The line; the next one's "made" starts here. `ops` are the builds,
    /// refits and compacting copies recorded since the last one.
    pub(super) fn line(&mut self, ops: [u64; 3]) -> String {
        let mib = |bytes: u64| bytes >> 20;
        let mut out = String::from("ray tracing structures the title holds, count = MiB (made since the last line):");
        for (i, name) in NAMES.iter().enumerate() {
            let Sum { count, bytes } = self.live[i];
            let _ = write!(out, "{} {name} {count} = {} ({})", if i == 0 { "" } else { "," }, mib(bytes), self.made[i]);
        }
        let _ = write!(
            out,
            "; of them streamed {} = {} ({}), built for refits {} = {}; top-level {} = {}; since the last line {} builds, {} refits, {} compacting copies",
            self.streamed.count,
            mib(self.streamed.bytes),
            self.streamed_made,
            self.refits.count,
            mib(self.refits.bytes),
            self.tops.count,
            mib(self.tops.bytes),
            ops[0],
            ops[1],
            ops[2]
        );
        self.made = [0; 5];
        self.streamed_made = 0;
        out
    }
}

/// Full builds, refits and compacting copies the title recorded since the
/// last line.
static OPS: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

/// One full bottom-level build went on the title's list.
pub(crate) fn built() {
    OPS[0].fetch_add(1, Ordering::Relaxed);
}

/// One refit of a bottom-level structure went on the title's list.
pub(crate) fn refitted() {
    OPS[1].fetch_add(1, Ordering::Relaxed);
}

/// One compacting copy went on the title's list.
pub(crate) fn copied() {
    OPS[2].fetch_add(1, Ordering::Relaxed);
}

/// The three counts, taken: the next line starts at none.
pub(super) fn ops() -> [u64; 3] {
    std::array::from_fn(|i| OPS[i].swap(0, Ordering::Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 1 << 20;

    #[test]
    fn the_line_parts_the_structures_by_size_and_says_what_was_made() {
        let mut tally = Tally::new();
        for size in [4096, 256 << 10, 300 << 10, 3 * MIB, 4 * MIB, 12 * MIB, 28 * MIB] {
            tally.made(false, size);
        }
        tally.made(true, 9 * MIB);
        tally.streamed(12 * MIB);
        tally.streamed(28 * MIB);
        tally.refits(3 * MIB);
        assert_eq!(
            tally.line([7, 120, 2]),
            "ray tracing structures the title holds, count = MiB (made since the last line): \
             up to 256 KiB 2 = 0 (2), to 1 MiB 1 = 0 (1), to 4 MiB 2 = 7 (2), to 16 MiB 1 = 12 (1), larger 1 = 28 (1); \
             of them streamed 2 = 40 (2), built for refits 1 = 3; top-level 1 = 9; \
             since the last line 7 builds, 120 refits, 2 compacting copies"
        );
        // What the title freed is gone from every sum it was in, and the next
        // line counts what was made after this one.
        tally.gone(Was { top: false, size: 28 * MIB, streamed: true, refits: false });
        tally.gone(Was { top: false, size: 3 * MIB, streamed: false, refits: true });
        tally.gone(Was { top: true, size: 9 * MIB, ..Was::default() });
        tally.made(false, 2 * MIB);
        assert_eq!(
            tally.line([0, 0, 0]),
            "ray tracing structures the title holds, count = MiB (made since the last line): \
             up to 256 KiB 2 = 0 (0), to 1 MiB 1 = 0 (0), to 4 MiB 2 = 6 (1), to 16 MiB 1 = 12 (0), larger 0 = 0 (0); \
             of them streamed 1 = 12 (0), built for refits 0 = 0; top-level 0 = 0; \
             since the last line 0 builds, 0 refits, 0 compacting copies"
        );
    }

    #[test]
    fn the_counts_of_what_was_recorded_start_again_at_each_line() {
        // Other tests of the process may record too: only what is added here.
        built();
        refitted();
        refitted();
        copied();
        let [builds, refits, copies] = ops();
        assert!(builds >= 1 && refits >= 2 && copies >= 1);
    }
}
