//! "Low video memory": lower values of the title's own for a graphics card with
//! little memory.
//!
//! While it is on, a row of [`LOWERED`] that the player left to the title is
//! asked at that level; a row the player set keeps its value. Off, nothing is
//! asked that would not be without it.

use std::sync::{Mutex, PoisonError};

use crate::knobs::{self, KNOB_COUNT, KNOBS};
use crate::model::Settings;

/// The rows and the level each takes, by its choice. Only what frees much and was
/// priced; the figures are in the contract.
const LOWERED: [(&str, u8); 2] = [("local_light_maps", 0), ("planar_reflections", 0)];

/// The most memory of a card it starts on for. One sold with 8 GB tells a little
/// less or more than 8 GiB; this is half way to the next size, 10 GB.
const MOST: u64 = 9 << 30;

/// The memory of the graphics card, as Windows tells it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    /// Its own (`DedicatedVideoMemory`), in bytes; 0: not told.
    pub own: u64,
    /// It works in the PC's memory (`D3D12_FEATURE_ARCHITECTURE1.UMA`): what
    /// it calls its own is no limit.
    pub shared: bool,
}

impl Card {
    /// Whether a player who chose nothing starts with it on.
    pub const fn starts_on(self) -> bool {
        self.own != 0 && self.own <= MOST && !self.shared
    }
}

/// The card of this process, once its device is open.
#[cfg(not(test))]
static CARD: Mutex<Option<Card>> = Mutex::new(None);
// A test's card is not the one of the test beside it.
#[cfg(test)]
thread_local!(static CARD: Mutex<Option<Card>> = const { Mutex::new(None) });

fn with_card<R>(what: impl FnOnce(&mut Option<Card>) -> R) -> R {
    let with = |card: &Mutex<Option<Card>>| what(&mut card.lock().unwrap_or_else(PoisonError::into_inner));
    #[cfg(not(test))]
    return with(&CARD);
    #[cfg(test)]
    CARD.with(with)
}

/// The start found the card.
pub fn set_card(card: Card) {
    with_card(|known| *known = Some(card));
}

/// What the card of this process starts with; off while none is known.
pub fn default_on() -> bool {
    with_card(|known| known.is_some_and(Card::starts_on))
}

#[cfg(test)]
pub(crate) fn forget_card() {
    with_card(|known| *known = None);
}

/// The rows it lowers, by [`KNOBS`] index.
pub(crate) fn rows() -> impl Iterator<Item = usize> {
    LOWERED.iter().filter_map(|(key, _)| knobs::by_key(key))
}

impl Settings {
    /// The choice title setting `index` is asked with: the player's, else the
    /// lower one while "Low video memory" is on, or the lowest soft shadows
    /// where the sun's are without noise. `None`: the title's own.
    pub fn asked(&self, index: usize) -> Option<u8> {
        let lowered = || LOWERED.iter().find(|(key, _)| KNOBS[index].key == *key).map(|(_, level)| *level);
        self.title[index].or_else(|| self.low_video_memory.then(lowered).flatten()).or_else(|| {
            (KNOBS[index].key == knobs::SOFT_SHADOWS && self.has_steady_sun()).then_some(0)
        })
    }

    /// [`Settings::asked`] of every setting.
    pub fn asked_levels(&self) -> [Option<u8>; KNOB_COUNT] {
        std::array::from_fn(|index| self.asked(index))
    }
}

#[cfg(test)]
mod tests;
