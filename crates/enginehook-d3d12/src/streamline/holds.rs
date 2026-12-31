//! When Reflex may hold the title's frames.
//!
//! Reflex takes away frames that wait for the card. When the processor is the
//! limit there are none, and a held frame is only a longer one: EngineHook
//! Revamped measured 5.2 ms a frame with an RTX 5070 Ti and a Ryzen 5700X3D, at
//! 45 frames a second and the card at half its power. So the mode rests until
//! the card falls behind.
//!
//! While the driver holds, no frame waits for the card whichever is the limit:
//! only a rest tells. A hold ends by itself, and each one that a rest shows to
//! be needed lasts twice as long as the one before.
//!
//! Frames are generated only with Reflex: then it never rests.
//!
//! The judge is EngineHook Revamped's (`reflex.rs`, Volteone and contributors,
//! GPL-3.0-or-later), without a change of its numbers.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Judge {
    holds: bool,
    /// Frames of this window, and those that found the card behind.
    ticks: u32,
    behind: u32,
    /// Windows of this hold still to come; of this rest, gone by.
    windows: u32,
    /// How many the next hold has.
    next: u32,
}

/// Two to three seconds of frames.
const WINDOW: u32 = 120;
const FIRST_HOLD: u32 = 8;
const LONGEST_HOLD: u32 = 128;
/// A rest this long: the next hold is a short one again.
const LONG_REST: u32 = 30;

impl Judge {
    const fn new() -> Judge {
        Judge { holds: true, ticks: 0, behind: 0, windows: 1, next: FIRST_HOLD }
    }

    /// One more frame; `Some`: the driver holds from here on, or no longer.
    fn tick(&mut self, behind: bool) -> Option<bool> {
        self.ticks += 1;
        self.behind += u32::from(behind);
        if self.ticks < WINDOW {
            return None;
        }
        let limited = self.behind * 4 >= WINDOW;
        (self.ticks, self.behind) = (0, 0);
        if self.holds {
            self.windows -= 1;
            if self.windows > 0 {
                return None;
            }
            (self.holds, self.windows) = (false, 0);
            return Some(false);
        }
        self.windows = (self.windows + 1).min(LONG_REST);
        if !limited {
            return None;
        }
        if self.windows == LONG_REST {
            self.next = FIRST_HOLD;
        }
        (self.holds, self.windows) = (true, self.next);
        self.next = (self.next * 2).min(LONGEST_HOLD);
        Some(true)
    }
}

static JUDGE: Mutex<Judge> = Mutex::new(Judge::new());
static RESTS: AtomicBool = AtomicBool::new(false);
/// Frames since the last line, those of them a rest let through, and what the
/// others were held.
static FRAMES: AtomicU64 = AtomicU64::new(0);
static RESTED: AtomicU64 = AtomicU64::new(0);
static HELD_US: AtomicU64 = AtomicU64::new(0);

/// Whether the mode rests now: the driver is then told that it is off.
pub(super) fn rests() -> bool {
    RESTS.load(Relaxed)
}

/// Another mode was chosen, or frames are generated: from the start again.
pub(super) fn anew() {
    if RESTS.swap(false, Relaxed) {
        tracing::info!("reflex: holds frames again");
    }
    *JUDGE.lock().unwrap_or_else(PoisonError::into_inner) = Judge::new();
}

/// A frame of play is about to read its input; `behind`: the card still had the
/// frame before the last one. Whether the driver may hold it.
pub(super) fn frame(behind: bool) -> bool {
    let (change, holds) = {
        let mut judge = JUDGE.lock().unwrap_or_else(PoisonError::into_inner);
        (judge.tick(behind), judge.holds)
    };
    if let Some(on) = change {
        RESTS.store(!on, Relaxed);
        tracing::info!(on, "reflex: holds frames only while the graphics card is the limit");
    }
    FRAMES.fetch_add(1, Relaxed);
    RESTED.fetch_add(u64::from(!holds), Relaxed);
    holds
}

/// The driver held a frame this long.
pub(super) fn held(us: u64) {
    HELD_US.fetch_add(us, Relaxed);
}

/// The minute's line; `None`: Reflex was asked for no frame.
pub(crate) fn line() -> Option<String> {
    let [frames, rested, us] = [&FRAMES, &RESTED, &HELD_US].map(|sum| sum.swap(0, Relaxed));
    text(frames, rested, us)
}

fn text(frames: u64, rested: u64, us: u64) -> Option<String> {
    let held = frames.checked_sub(rested).filter(|_| frames != 0)?;
    let each = us as f64 / held.max(1) as f64 / 1e3;
    Some(format!("Reflex, last 60 s: {frames} frames, {rested} not held because the card was not the limit, {held} held {each:.1} ms each"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reflex_rests_while_the_processor_is_the_limit() {
        let mut judge = Judge::new();
        let run = |judge: &mut Judge, behind: bool, windows: u32| (0..windows * WINDOW).filter_map(|_| judge.tick(behind)).collect::<Vec<_>>();
        assert_eq!(run(&mut judge, false, 1), [false], "the first look");
        assert_eq!(run(&mut judge, false, 1000), Vec::<bool>::new(), "the card waits: nothing is held");
        assert_eq!(run(&mut judge, true, 1), [true]);
        // The card is the limit: each hold is longer, and a rest is one window.
        assert_eq!(run(&mut judge, true, FIRST_HOLD + 1), [false, true]);
        assert_eq!(run(&mut judge, true, FIRST_HOLD * 2 + 1), [false, true]);
        for _ in 0..10 {
            let hold = judge.windows;
            assert_eq!(run(&mut judge, true, hold + 1), [false, true]);
        }
        assert_eq!(judge.windows, LONGEST_HOLD);
    }

    #[test]
    fn the_minute_says_what_was_held() {
        assert_eq!(text(0, 0, 0), None);
        assert!(text(1000, 1000, 0).unwrap().ends_with("0 held 0.0 ms each"));
        assert!(text(1000, 200, 4_160_000).unwrap().ends_with("200 not held because the card was not the limit, 800 held 5.2 ms each"));
    }
}
