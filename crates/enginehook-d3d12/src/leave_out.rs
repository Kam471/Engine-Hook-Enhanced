//! Passes of the title that the player leaves out: the light in the depth of
//! water, and the shadows of far lights by rays. A pass is known by its
//! programs. One that is left out is not recorded, and what it writes stays as
//! it was, so a change counts from the next frame on. Which programs these are,
//! and that a picture goes on without them, is from Darner's `render/light.rs`
//! (GPL-3.0-or-later), by way of EngineHook Revamped.

use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

/// The light in the water's volume, in tiles.
pub const WATER: u8 = 1;
/// Shadows of far lights, by rays.
pub const DISTANT: u8 = 2;

/// The first eight bytes of the BLAKE3 of a program's container.
const PARTS: [(u64, u8); 6] = [
    (0x5dc3_b259_8662_2949, WATER),
    (0x6f22_5b64_1c5b_0708, WATER),
    (0xa1b2_0bc4_7e3c_9597, DISTANT),
    (0xe8c9_6235_8d86_2e3f, DISTANT),
    (0x1782_9ac7_1aab_4e8d, DISTANT),
    (0xafee_a48b_bb99_13ad, DISTANT),
];

static WITHOUT: AtomicU8 = AtomicU8::new(0);

/// The passes to leave out from now on, all others run.
pub fn set(parts: u8) {
    WITHOUT.store(parts, Relaxed);
}

/// Whether any is left out: one relaxed load, before the bound pipeline is read.
#[inline]
pub(crate) fn any() -> bool {
    WITHOUT.load(Relaxed) != 0
}

/// Which of the passes a pipeline with these programs belongs to.
pub(crate) fn of<'a>(containers: impl Iterator<Item = &'a [u8]>) -> u8 {
    containers.fold(0, |all, container| all | part(name(container)))
}

fn name(container: &[u8]) -> u64 {
    blake3::hash(container).as_bytes()[..8].iter().fold(0, |name, &byte| name << 8 | u64::from(byte))
}

fn part(name: u64) -> u8 {
    PARTS.iter().find(|(program, _)| *program == name).map_or(0, |&(_, part)| part)
}

/// Whether the pass is not recorded now.
#[inline]
pub(crate) fn now(part: u8) -> bool {
    part != 0 && part & WITHOUT.load(Relaxed) != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The one test of the shared choice; it leaves it as it was.
    #[test]
    fn a_pass_is_left_out_while_the_player_wants_it() {
        assert_eq!([PARTS[1].0, PARTS[3].0, 1].map(part), [WATER, DISTANT, 0]);
        let of = || [WATER, DISTANT, 0].map(now);
        assert_eq!((of(), any()), ([false; 3], false));
        set(WATER);
        assert_eq!((of(), any()), ([true, false, false], true));
        set(0);
        assert_eq!((of(), any()), ([false; 3], false));
        // BLAKE3 of nothing begins with af1349b9f5f9a1a6.
        assert_eq!(name(b""), 0xaf13_49b9_f5f9_a1a6);
    }
}
