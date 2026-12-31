//! The rate the game runs at, for its scripts when there is no cap.
//!
//! The title's scripts ask for the frames a second of the cap to turn a time
//! into frames. Without a cap no number stands for it, and the title's ceiling
//! of 1000 made those times many times too long.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Instant;

use crate::pacing::CEILING;

/// The title's own fastest rate. A slower PC is told this as well: a console
/// that misses 60 does the same, and below it the title lets twice as many of
/// its timers run in a frame.
const LEAST: f32 = 60.0;
/// The mean follows the last second or so.
const MEMORY: f32 = 1.0;
/// A longer frame is a stall and counts as this much.
const LONGEST: f32 = 0.1;

/// When the last frame started, in nanoseconds since the first; 0: none yet.
static LAST: AtomicU64 = AtomicU64::new(0);
/// The mean time of a frame, seconds.
static MEAN: AtomicU32 = AtomicU32::new((1.0 / LEAST).to_bits());

/// A frame of the game starts. One thread, the title's own, comes here.
pub(super) fn frame() {
    static FIRST: OnceLock<Instant> = OnceLock::new();
    let now = FIRST.get_or_init(Instant::now).elapsed().as_nanos() as u64 + 1;
    let last = LAST.swap(now, Ordering::Relaxed);
    if last != 0 {
        let mean = f32::from_bits(MEAN.load(Ordering::Relaxed));
        MEAN.store(next(mean, (now - last) as f32 * 1e-9).to_bits(), Ordering::Relaxed);
    }
}

/// Frames a second now, whole.
pub(super) fn now() -> u32 {
    told(f32::from_bits(MEAN.load(Ordering::Relaxed)))
}

/// The mean after a frame of `step` seconds.
pub(super) fn next(mean: f32, step: f32) -> f32 {
    let step = step.min(LONGEST);
    mean + (step - mean) * (step / MEMORY)
}

pub(super) fn told(mean: f32) -> u32 {
    (1.0 / mean).clamp(LEAST, CEILING as f32).round() as u32
}
