//! The title's per-frame texture job: what one entry asks for, and how often
//! the title answered that there is no room for it.
//!
//! Once a frame the title walks its lists of textures whose level must change
//! and adds them to one job while the job's memory fits the room it was told
//! ([`crate::budget::Gauge::title_used`]). The first entry that does not fit
//! ends the walk of that list and of the lists after it. [`past_the_room`] says
//! which entries go in all the same, so that a full card shows a texture too
//! short, never none.

use std::sync::atomic::{AtomicU64, Ordering};

/// What one entry of the job asks for. A level is the title's: 0 holds no
/// texture, 1 is the shortest one it can show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// A shorter texture, or none.
    Lower,
    /// A texture that holds nothing yet, at the lowest level.
    FirstLowest,
    /// A texture that holds nothing yet, above the lowest level.
    FirstAbove,
    /// A longer texture than the one it has.
    Raise,
}

impl Ask {
    pub const ALL: [Self; 4] = [Self::Lower, Self::FirstLowest, Self::FirstAbove, Self::Raise];

    /// The change from level `current` to level `target`.
    pub const fn of(current: u8, target: u8) -> Self {
        if target <= current {
            Self::Lower
        } else if current != 0 {
            Self::Raise
        } else if target == 1 {
            Self::FirstLowest
        } else {
            Self::FirstAbove
        }
    }

    /// Its name in the figures.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Lower => "lower",
            Self::FirstLowest => "first-at-lowest",
            Self::FirstAbove => "first-above-lowest",
            Self::Raise => "raise",
        }
    }
}

/// The first loads one job may hold past the room: the title's own bound for a
/// job in play, which it lifts while it loads a world. At the usual 4 to 32 KiB
/// of a lowest level a frame adds one or two MiB.
pub const FIRST_LOADS_PAST: u32 = 128;

/// Whether an entry the title found no room for goes into the job all the same.
///
/// - A lowering always: it is how memory comes back, and its own cost is held
///   to [`crate::budget::SHRINK_IN_FLIGHT`] where the shorter texture is made.
/// - A first load at the lowest level, while the job holds fewer than
///   [`FIRST_LOADS_PAST`] first loads and `block_ready`: an empty block for
///   small textures is on the card already, so no heap is asked for. Without
///   one the entry stays in the title's list and is tried again next frame.
/// - Nothing else: a longer texture waits for room, and a first load above the
///   lowest level is lowered by the title when there is none.
///
/// Asked only after a refusal: with room no answer of the title changes.
pub fn past_the_room(ask: Ask, first_loads: u32, block_ready: impl FnOnce() -> bool) -> bool {
    match ask {
        Ask::Lower => true,
        Ask::FirstLowest => first_loads < FIRST_LOADS_PAST && block_ready(),
        Ask::FirstAbove | Ask::Raise => false,
    }
}

/// Entries that stayed out of a job for lack of room, by [`Ask`]. The walk of a list ends
/// at the first, so one entry that waits counts once a frame.
#[derive(Debug, Default)]
pub struct Refused([AtomicU64; Ask::ALL.len()]);

impl Refused {
    pub const fn new() -> Self {
        Self([const { AtomicU64::new(0) }; Ask::ALL.len()])
    }

    pub fn note(&self, ask: Ask) {
        self.0[ask as usize].fetch_add(1, Ordering::Relaxed);
    }

    /// The counts so far, in the order of [`Ask::ALL`].
    pub fn read(&self) -> [u64; Ask::ALL.len()] {
        std::array::from_fn(|i| self.0[i].load(Ordering::Relaxed))
    }
}

/// The running title's refusals: the adapter notes, the memory figures read.
pub static REFUSED: Refused = Refused::new();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_of_level_is_named_by_where_it_starts_and_ends() {
        for (current, target, ask) in [
            (4, 0, Ask::Lower),
            (2, 1, Ask::Lower),
            (2, 2, Ask::Lower),
            (0, 0, Ask::Lower),
            (0, 1, Ask::FirstLowest),
            (0, 2, Ask::FirstAbove),
            (0, 4, Ask::FirstAbove),
            (1, 2, Ask::Raise),
        ] {
            assert_eq!(Ask::of(current, target), ask, "{current} to {target}");
        }
    }

    #[test]
    fn only_a_lowering_and_a_lowest_first_load_go_past_the_room() {
        for ask in [Ask::FirstAbove, Ask::Raise] {
            assert!(!past_the_room(ask, 0, || true), "{ask:?}");
        }
        assert!(past_the_room(Ask::Lower, u32::MAX, || unreachable!("a lowering asks for no block")));
        assert!(past_the_room(Ask::FirstLowest, FIRST_LOADS_PAST - 1, || true));
        assert!(!past_the_room(Ask::FirstLowest, FIRST_LOADS_PAST - 1, || false), "no block: it waits");
        assert!(!past_the_room(Ask::FirstLowest, FIRST_LOADS_PAST, || true), "the rest in the next frame");
    }

    #[test]
    fn each_kind_is_counted_apart_in_the_order_of_all() {
        let refused = Refused::new();
        refused.note(Ask::FirstLowest);
        refused.note(Ask::FirstLowest);
        refused.note(Ask::Raise);
        assert_eq!(refused.read(), [0, 2, 0, 1]);
        for (i, ask) in Ask::ALL.into_iter().enumerate() {
            assert_eq!(ask as usize, i);
        }
    }
}
