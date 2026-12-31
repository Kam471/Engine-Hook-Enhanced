//! Boxes that are covered for a moment: what a box was in the last frames, in a
//! table that every thread asks without a lock.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Frames covered that are a moment, and frames seen before it.
const MOMENT: u8 = 3;
const STEADY: u8 = 5;
/// Frames in which nobody has to ask for a box: a thread can be a frame early.
const PATIENCE: u32 = 2;

/// What a box was when it was last asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Seen {
    pub frame: u32,
    /// The camera's number when the box was last seen, its low bits.
    pub view: u16,
    /// Frames seen in a row before the last covered ones.
    pub seen: u8,
    /// Frames covered since; past a moment it stays.
    pub covered: u8,
}

impl Seen {
    fn word(self) -> u64 {
        u64::from(self.frame) | u64::from(self.view) << 32 | u64::from(self.seen) << 48 | u64::from(self.covered) << 56
    }

    fn of(word: u64) -> Self {
        Seen { frame: word as u32, view: (word >> 32) as u16, seen: (word >> 48) as u8, covered: (word >> 56) as u8 }
    }
}

/// A box seen, covered for `frames`, and seen again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Gap {
    pub frames: u8,
    /// The camera was the same before and after.
    pub still: bool,
}

/// What a box is after the answer of this frame, and the gap that ends with it.
pub(super) fn step(before: Option<Seen>, frame: u32, covered: bool, view: u32) -> (Seen, Option<Gap>) {
    let view = view as u16;
    let known = before.filter(|b| frame.wrapping_sub(b.frame) <= PATIENCE);
    let Some(b) = known else {
        // Covered from the start is no gap.
        return (Seen { frame, view, seen: u8::from(!covered), covered: if covered { MOMENT + 1 } else { 0 } }, None);
    };
    if b.frame == frame {
        return (b, None);
    }
    if covered {
        let covered = (b.covered + 1).min(MOMENT + 1);
        return (Seen { frame, covered, ..b }, None);
    }
    let gap = (1..=MOMENT).contains(&b.covered) && b.seen >= STEADY;
    let gap = gap.then_some(Gap { frames: b.covered, still: b.view == view });
    let seen = if b.covered == 0 { b.seen.saturating_add(1) } else { 1 };
    (Seen { frame, view, seen, covered: 0 }, gap)
}

/// A box's number: which question it is, and the box and the eye to the bit.
pub(super) fn key(question: u64, parts: [[u64; 2]; 3]) -> u64 {
    let mut key = 0;
    // The question is a word like the others: a small number of its own would only turn a
    // few bits of the first one, and two boxes would have one key.
    for word in std::iter::once(question + 1).chain(parts.into_iter().flatten()) {
        key = (key ^ word).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        key ^= key >> 29;
    }
    key.max(1)
}

const WAYS: usize = 4;
const SETS: usize = 1 << 14;
/// Pairs of a key and what it was. Two threads that take one pair at a time lose a
/// box to each other, which then starts anew: a gap is missed, none made up.
static TABLE: [[AtomicU64; 2]; WAYS * SETS] = [const { [const { AtomicU64::new(0) }; 2] }; WAYS * SETS];

/// Takes the answer for a box; the gap that ends with it.
pub(super) fn asked(key: u64, frame: u32, covered: bool, view: u32) -> Option<Gap> {
    let set = (key >> 40) as usize % SETS * WAYS;
    let set = &TABLE[set..set + WAYS];
    if let Some(at) = set.iter().find(|at| at[0].load(Relaxed) == key) {
        let (now, gap) = step(Some(Seen::of(at[1].load(Relaxed))), frame, covered, view);
        at[1].store(now.word(), Relaxed);
        return gap;
    }
    // The one nobody asked for the longest.
    let oldest = set.iter().max_by_key(|at| frame.wrapping_sub(Seen::of(at[1].load(Relaxed)).frame))?;
    let (now, _) = step(None, frame, covered, view);
    oldest[0].store(key, Relaxed);
    oldest[1].store(now.word(), Relaxed);
    None
}
