//! The offer of the Play page to pack the converted files of an earlier version again
//! ([`crate::repack`]): what is left, what it needs and about how long it takes. Nothing
//! starts by itself, and the game can be played without it.

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use enginehook_adapter::dstorage::repack::{self, Left};
use enginehook_host::layout;

use super::{driver_cache, words};

const GB: u64 = 1 << 30;
/// Unpacked bytes a thread does in a second (measured: 0.22 GB/s on eight).
const SPEED: u64 = 27_000_000;

/// What the last count found, until the page takes it.
static FOUND: Mutex<Option<Left>> = Mutex::new(None);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Repack {
    /// `None`: not counted yet.
    pub left: Option<Left>,
    /// The player pressed the button and has to confirm.
    pub confirm: bool,
}

/// What the card says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Offer {
    pub text: String,
    /// The drive has the room.
    pub possible: bool,
}

/// Counts what is left in the stores under `cache`; for a thread that may wait for the
/// disk. Stores that cannot be read offer nothing: the next start says what is wrong.
pub(super) fn look(cache: &Path) {
    let left = driver_cache::held(|| repack::left(&cache.join(layout::ASSETS)).unwrap_or_default());
    *FOUND.lock().unwrap_or_else(PoisonError::into_inner) = left;
}

/// About how many minutes `raw` unpacked bytes take: whole fives, never too few.
fn minutes(raw: u64, threads: usize) -> u64 {
    (raw / (SPEED * threads.max(1) as u64)).div_ceil(300).max(1) * 5
}

impl Repack {
    /// Takes what a count found, if one ended.
    pub fn counted(&mut self) {
        if let Some(left) = FOUND.lock().unwrap_or_else(PoisonError::into_inner).take() {
            self.left = Some(left);
        }
    }

    /// `None`: nothing is left to pack again, or it is not known. `free`: bytes on the
    /// drive; `threads`: those the work takes.
    pub fn offer(&self, free: Option<u64>, threads: usize) -> Option<Offer> {
        let left = self.left.filter(|left| !left.is_empty())?;
        let needed = left.needs().div_ceil(GB);
        if let Some(free) = free.filter(|free| *free < left.needs()) {
            return Some(Offer { text: words::repack_short(needed, free / GB), possible: false });
        }
        let text = if self.confirm { words::repack_confirm(needed, left.grows().div_ceil(GB)) } else { words::repack_offer(minutes(left.raw(), threads)) };
        Some(Offer { text, possible: true })
    }
}

#[cfg(test)]
pub(super) mod tests {
    use enginehook_cache::Tally;

    use super::*;

    /// The stores of a whole game, all in the form of before.
    pub(in super::super) fn whole() -> Left {
        let of = |entries, stored, raw| Tally { entries, stored, raw, all: 2 * entries, stamped: true };
        Left { textures: of(1_534_634, 60 * GB, 144 * GB), world: of(423_323, 56 * GB, 113 * GB) }
    }

    #[test]
    fn it_is_offered_only_when_something_is_left_and_there_is_room() {
        assert_eq!(Repack::default().offer(None, 8), None, "not counted yet");
        let mut repack = Repack { left: Some(Left::default()), confirm: false };
        assert_eq!(repack.offer(None, 8), None, "nothing left");
        repack.left = Some(whole());
        assert_eq!(repack.offer(None, 8), Some(Offer { text: words::repack_offer(25), possible: true }));
        let few = repack.offer(Some(9 * GB), 8).unwrap();
        assert!(!few.possible && few.text.contains(" 9 GB"), "{}", few.text);
        repack.confirm = true;
        assert_eq!(repack.offer(Some(whole().needs()), 8).unwrap().text, words::repack_confirm(whole().needs().div_ceil(GB), 21));
    }

    #[test]
    fn the_time_goes_with_what_is_left_and_the_threads() {
        assert_eq!([minutes(0, 8), minutes(GB, 8), minutes(257 * GB, 8), minutes(257 * GB, 4), minutes(GB, 0)], [5, 5, 25, 45, 5]);
    }
}
