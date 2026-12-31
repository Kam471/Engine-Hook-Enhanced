//! What the title lays over the whole picture: its film grain, and a texture
//! with a colour. Both are asked for by the time of day, the weather, scripts
//! and what happens to the player, frame by frame, and neither has a setting. A
//! player saw grain that came after half an hour and stayed until a restart.
//!
//! - The grain is `postfx_noise`, one of the numbers the title makes for a frame
//!   out of the time of day; the function that turns them into what the last
//!   program over the picture reads is called at one place. In place of that call
//!   the number is made 0 first, its default. (Its place among them, and the
//!   call, are from larp's `screenfx.rs`, larpcity, GPL-3.0-or-later, by way of
//!   Visix.)
//! - How much there is of the texture is the fourth number one function answers;
//!   at 0 the title's program leaves it out. (From Darner's `engine/effects.rs`,
//!   GPL-3.0-or-later, by way of EngineHook Revamped.)
//!
//! How much there is of each goes into the log when it comes or goes, left out or
//! not: so a log says whether it was one of them.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::{Acquire, Relaxed, Release}};

/// The numbers of a frame, and the grain's place among them.
const VALUES: usize = 0x0ab4_8d40;
const NOISE: usize = 0x28f;

/// 1: both are left out.
static WITHOUT: AtomicU32 = AtomicU32::new(0);
/// Where the grain's number is, and the function that was called.
static NUMBER: AtomicUsize = AtomicUsize::new(0);
static BUILDS: AtomicUsize = AtomicUsize::new(0);
/// What the title wanted last, the bits of it.
static GRAIN: AtomicU32 = AtomicU32::new(0);
static LAID: AtomicU32 = AtomicU32::new(0);

pub(super) static TITLES_OVERLAY: AtomicUsize = AtomicUsize::new(0);

pub(super) fn begin(image_base: usize, builds: usize) {
    NUMBER.store(image_base + VALUES + 4 * NOISE, Release);
    BUILDS.store(builds, Release);
}

/// In place of the title's call: its own arguments go through untouched.
#[unsafe(naked)]
pub(super) extern "system" fn picture_settings() {
    core::arch::naked_asm!(
        "push rax",
        "push rcx",
        "mov rax, qword ptr [rip + {number}]",
        "mov ecx, dword ptr [rax]",
        "mov dword ptr [rip + {grain}], ecx",
        "cmp dword ptr [rip + {without}], 0",
        "je 2f",
        "mov dword ptr [rax], 0",
        "2:",
        "pop rcx",
        "pop rax",
        "jmp qword ptr [rip + {builds}]",
        number = sym NUMBER,
        grain = sym GRAIN,
        without = sym WITHOUT,
        builds = sym BUILDS,
    )
}

/// A colour, how much there is of it, and which part of the texture.
type Overlay = [f32; 8];
const OF_IT: usize = 3;

pub(super) extern "system" fn overlay(this: usize, out: *mut Overlay, settings: usize) {
    // SAFETY: the title's function, with its own arguments; it gives room for
    // all of it.
    unsafe {
        let title: extern "system" fn(usize, *mut Overlay, usize) = std::mem::transmute(TITLES_OVERLAY.load(Acquire));
        title(this, out, settings);
        LAID.store((*out)[OF_IT].to_bits(), Relaxed);
        if WITHOUT.load(Relaxed) != 0 {
            (*out)[OF_IT] = 0.0;
        }
    }
}

/// What was told last, and how often.
static TOLD: [AtomicU32; 2] = [const { AtomicU32::new(0) }; 2];
static LINES: AtomicU32 = AtomicU32::new(0);
const MOST_LINES: u32 = 100;

/// Whether `now` is news after `told`: it came, it went, or it is another half of
/// it more or less.
fn news(told: f32, now: f32) -> bool {
    let none = |v: f32| !v.is_finite() || v.abs() < 1e-3;
    match (none(told), none(now)) {
        (true, true) => false,
        (false, false) => (now / told - 1.0).abs() >= 0.5,
        _ => true,
    }
}

/// Every frame: the player's choice, and a line when one of them comes or goes.
pub(super) fn follow(kept: bool) {
    WITHOUT.store(u32::from(!kept), Relaxed);
    let now = [&GRAIN, &LAID].map(|amount| amount.load(Relaxed));
    let told = [0, 1].map(|n| f32::from_bits(TOLD[n].load(Relaxed)));
    let changed = (0..2).any(|n| news(told[n], f32::from_bits(now[n])));
    if changed && LINES.load(Relaxed) < MOST_LINES {
        LINES.fetch_add(1, Relaxed);
        (0..2).for_each(|n| TOLD[n].store(now[n], Relaxed));
        tracing::info!(grain = f32::from_bits(now[0]), overlay = f32::from_bits(now[1]), left_out = !kept, "picture: what the game lays over all of it");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The one test of the shared numbers.
    #[test]
    fn the_grain_is_nought_before_the_title_reads_it() {
        static AMOUNT: AtomicU32 = AtomicU32::new(0);
        extern "system" fn titles(a: usize, b: f32) -> f32 {
            a as f32 + b * f32::from_bits(AMOUNT.load(Relaxed))
        }
        NUMBER.store(AMOUNT.as_ptr() as usize, Release);
        BUILDS.store(titles as *const () as usize, Release);
        // SAFETY: it passes everything on to the function above.
        let ours = unsafe { std::mem::transmute::<extern "system" fn(), extern "system" fn(usize, f32) -> f32>(picture_settings) };
        AMOUNT.store(0.5f32.to_bits(), Relaxed);
        assert_eq!((ours(3, 4.0), f32::from_bits(GRAIN.load(Relaxed))), (5.0, 0.5));
        WITHOUT.store(1, Relaxed);
        assert_eq!((ours(3, 4.0), f32::from_bits(GRAIN.load(Relaxed))), (3.0, 0.5), "what was wanted is known");

        extern "system" fn lays(_: usize, out: *mut Overlay, _: usize) {
            // SAFETY: the test's own room.
            unsafe { *out = [0.25; 8] };
        }
        TITLES_OVERLAY.store(lays as *const () as usize, Release);
        let mut out = [0.0; 8];
        overlay(0, &mut out, 0);
        assert_eq!(out, [0.25, 0.25, 0.25, 0.0, 0.25, 0.25, 0.25, 0.25]);
        WITHOUT.store(0, Relaxed);
        overlay(0, &mut out, 0);
        assert_eq!(out, [0.25; 8]);
    }

    #[test]
    fn a_line_when_it_comes_goes_or_grows() {
        assert!(news(0.0, 0.2) && news(0.2, 0.0) && news(0.2, 0.4) && news(0.4, 0.1));
        assert!(!news(0.0, 0.0) && !news(0.2, 0.25) && !news(0.0, f32::NAN));
    }
}
