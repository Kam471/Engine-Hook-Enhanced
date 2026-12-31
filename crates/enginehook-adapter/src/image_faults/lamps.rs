//! The lamps of a frame that have a shadow map, and what became of them.

use std::collections::HashMap;

use super::{At, read};

/// The maps of a frame: 2 large, 10 middle and 8 small ones; and the types of a lamp.
pub(super) const PLACES: usize = 20;
pub(super) const KINDS: usize = 4;
/// The first of them in the title's table of all lamp maps, behind the cached ones.
pub(super) const FIRST_PLACE: u32 = 84;
/// The first place of the small maps.
const SMALL_PLACES: u32 = 12;
const SMALL: u8 = 1;

/// A record of the title: its size, and the lamp's type, number, marks, cached map
/// (below 0: none), place and tier in it.
const RECORD: usize = 752;
const KIND: usize = 0;
const NUMBER: usize = 568;
const MARKS: usize = 576;
const CACHED: usize = 580;
const PLACE: usize = 582;
const TIER: usize = 596;

/// Marks: the lamp has moving casters, still ones, was changed; its map needs nothing more.
const MOVING: u32 = 4;
const STILL: u32 = 2;
const CHANGED: u32 = 0x40;
const FINISHED: u32 = 0x400;

/// A lamp with a shadow map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Lamp {
    pub number: u64,
    pub kind: u32,
    pub marks: u32,
    pub cached: bool,
    /// 0 to 19.
    pub place: u32,
    pub tier: u8,
}

impl Lamp {
    /// Whether the title draws into the lamp's map of this frame. A cached lamp without
    /// moving casters is read from its cached map.
    pub fn draws(&self) -> bool {
        let casters = self.marks & (MOVING | STILL);
        let some = if self.cached { casters == MOVING | STILL || casters != 0 && self.marks & CHANGED != 0 } else { casters != 0 };
        some && self.marks & FINISHED == 0
    }

    pub fn small_in_middle(&self) -> bool {
        self.tier == SMALL && self.place < SMALL_PLACES
    }
}

/// What the title decided for a frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Frame {
    pub lamps: Vec<Lamp>,
    /// As many as the title allows.
    pub full: bool,
}

/// # Safety
/// `at` names the title's records, or some of that form.
pub(super) unsafe fn frame(at: &At) -> Frame {
    // SAFETY: by this function's contract; the title has room for 20 records.
    unsafe {
        let count = usize::try_from(read::<i32>(at.count)).unwrap_or(0).min(PLACES);
        let lamp = |n: usize| {
            let record = at.records + n * RECORD;
            // A place below the first is no map of the frame.
            let place = u32::try_from(read::<i16>(record + PLACE)).ok()?.checked_sub(FIRST_PLACE)?;
            Some(Lamp {
                number: read(record + NUMBER),
                kind: read(record + KIND),
                marks: read(record + MARKS),
                cached: read::<i16>(record + CACHED) >= 0,
                place,
                tier: read(record + TIER),
            })
        };
        Frame { lamps: (0..count).filter_map(lamp).collect(), full: count >= usize::from(read::<u8>(at.limit)) }
    }
}

/// Every two lamps that both draw into the map of one place.
pub(super) fn shared(lamps: &[Lamp]) -> impl Iterator<Item = (Lamp, Lamp)> + '_ {
    let draws = |lamp: &&Lamp| lamp.draws();
    lamps.iter().enumerate().filter(move |(_, a)| draws(a)).flat_map(move |(n, a)| {
        lamps[n + 1..].iter().filter(draws).filter(|b| a.place == b.place).map(|b| (*a, *b))
    })
}

/// Frames without a shadow that are a moment; longer, the lamp was given up.
const MOMENT: u32 = 3;
/// Frames with one before it, or the lamp was coming and going anyway.
const STEADY: u32 = 5;

/// A lamp that had its shadow, not for a moment, and has it again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Gap {
    pub lamp: u64,
    pub frames: u32,
    /// It asked for a map in every frame of the gap.
    pub asked: bool,
    /// In one of them as many lamps as allowed had one.
    pub full: bool,
}

#[derive(Clone, Copy, Default)]
struct Track {
    with: u32,
    without: u32,
    asked: u32,
    full: bool,
}

/// The lamps that had a shadow in the last frames.
#[derive(Default)]
pub(super) struct Shadows(HashMap<u64, Track>);

impl Shadows {
    /// Takes the next frame; `asked`: the lamps that asked for a map in it.
    pub fn frame(&mut self, frame: &Frame, asked: &[u64], mut gap: impl FnMut(Gap)) {
        let has = |lamp: u64| frame.lamps.iter().any(|l| l.number == lamp);
        self.0.retain(|&lamp, track| {
            if has(lamp) {
                return true;
            }
            track.without += 1;
            track.asked += u32::from(asked.contains(&lamp));
            track.full |= frame.full;
            track.without <= MOMENT
        });
        for (n, lamp) in frame.lamps.iter().enumerate() {
            // A copy of a lamp has the lamp's number.
            if frame.lamps[..n].iter().any(|before| before.number == lamp.number) {
                continue;
            }
            let track = self.0.entry(lamp.number).or_default();
            if track.without == 0 {
                track.with += 1;
                continue;
            }
            let was = std::mem::replace(track, Track { with: 1, ..Track::default() });
            if was.with >= STEADY {
                gap(Gap { lamp: lamp.number, frames: was.without, asked: was.asked == was.without, full: was.full });
            }
        }
    }
}
