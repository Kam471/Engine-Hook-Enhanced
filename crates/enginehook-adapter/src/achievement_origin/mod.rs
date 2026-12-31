//! Seam `policy/achievement-origin`: whether the title found an achievement
//! done in the save it loaded, or the player did it now.
//!
//! The title keeps a tracker for each achievement and evaluates it from time
//! to time. A tracker whose save was just restored carries a flag that its
//! first evaluation clears; what that evaluation reports was in the save. The
//! stub keeps the flag, by achievement, before the title's own instruction
//! clears it. No call and no lock: a few instructions, at an evaluation.

mod install;
#[cfg(test)]
mod tests;

use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

pub use install::{audit, install};

use crate::cpu_heaps::far_jump;

/// Seam of the achievements' origin.
pub const SEAM: &str = "policy/achievement-origin";

/// More than the title has trackers for (55).
const ROWS: usize = 64;

/// The flag each achievement's last evaluation began with. Written by the stub.
static FIRST: [AtomicU8; ROWS] = [const { AtomicU8::new(0) }; ROWS];

/// Whether the last evaluation of achievement `id` was the first one of the
/// loaded save. A finished achievement is not evaluated again.
pub fn found_in_a_save(id: u32) -> bool {
    first(&FIRST, id)
}

fn first(kept: &[AtomicU8; ROWS], id: u32) -> bool {
    kept.get(id as usize).is_some_and(|flag| flag.load(Relaxed) == 1)
}

/// In place of the title's two instructions `displaced`: `movzx eax, [rdi+22h];
/// mov ecx, [rdi+14h]; cmp ecx, ROWS; jae +13; mov rdx, kept; mov [rdx+rcx], al`,
/// then the two, then the jump to `back`. `rax`, `rcx`, `rdx` and the flags
/// hold nothing there.
fn stub(kept: usize, displaced: &[u8], back: usize) -> Vec<u8> {
    let mut stub = vec![0x0F, 0xB6, 0x47, 0x22, 0x8B, 0x4F, 0x14, 0x83, 0xF9, ROWS as u8, 0x73, 13, 0x48, 0xBA];
    stub.extend_from_slice(&(kept as u64).to_le_bytes());
    stub.extend_from_slice(&[0x88, 0x04, 0x0A]);
    stub.extend_from_slice(displaced);
    stub.extend_from_slice(&far_jump(back));
    stub
}
