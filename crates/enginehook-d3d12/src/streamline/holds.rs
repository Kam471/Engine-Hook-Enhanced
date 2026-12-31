//! When Reflex may hold the title's frames.
//!
//! Reflex takes away frames that wait for the card. When the processor is the
//! limit there are none, and a held frame is only a longer one: EngineHook
//! Revamped measured 5.2 ms a frame with an RTX 5070 Ti and a Ryzen 5700X3D, at
//! 45 frames a second and the card at half its power. So the mode rests while
//! the card has time to spare.
//!
//! That fork finds it out by trying: every few seconds, later every few minutes,
//! it lets go for a while and looks whether frames queue up. With the card at
//! its limit each try is input that lags (a player's log: six times in one run).
//! Here nothing is tried. The driver measures how much of a frame the card works
//! ([`busy`], Reflex's own report), and Reflex rests only when that says the card
//! has a good part of every frame free. Without the report it never rests. It is
//! back within a few frames of the card falling behind.
//!
//! Frames are generated only with Reflex: then it never rests.
//!
//! The idea is EngineHook Revamped's (`reflex.rs`, Volteone and contributors,
//! GPL-3.0-or-later).

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, PoisonError};

use super::abi;

/// Between two looks at the driver's report.
const WINDOW: u32 = 60;
/// So many looks in a row have to find the card with time to spare.
const LOOKS: u32 = 3;
/// The card works at most this part of a frame: it has time to spare.
const SPARE: f32 = 0.80;
/// It works more than this: it is the limit again.
const FULL: f32 = 0.90;
/// As it is after so many frames in a row that found it still on the one before.
const LATE: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Judge {
    holds: bool,
    ticks: u32,
    /// Looks in a row with time to spare.
    spare: u32,
    /// Frames in a row that found the card behind.
    late: u32,
}

impl Judge {
    const fn new() -> Judge {
        Judge { holds: true, ticks: 0, spare: 0, late: 0 }
    }

    /// One more frame; `Some`: the driver holds from here on, or no longer.
    fn tick(&mut self, behind: bool, busy: impl FnOnce() -> Option<f32>) -> Option<bool> {
        self.late = if behind { self.late + 1 } else { 0 };
        if !self.holds && self.late >= LATE {
            *self = Judge::new();
            return Some(true);
        }
        self.ticks += 1;
        if self.ticks < WINDOW {
            return None;
        }
        self.ticks = 0;
        let busy = busy();
        if self.holds {
            self.spare = if busy.is_some_and(|part| part <= SPARE) { self.spare + 1 } else { 0 };
            if self.spare < LOOKS {
                return None;
            }
            (self.holds, self.spare, self.late) = (false, 0, 0);
            return Some(false);
        }
        if busy.is_none_or(|part| part > FULL) {
            *self = Judge::new();
            return Some(true);
        }
        None
    }
}

static JUDGE: Mutex<Judge> = Mutex::new(Judge::new());
static RESTS: AtomicBool = AtomicBool::new(false);
/// Frames since the last line, those of them a rest let through, and what the
/// others were held.
static FRAMES: AtomicU64 = AtomicU64::new(0);
static RESTED: AtomicU64 = AtomicU64::new(0);
static HELD_US: AtomicU64 = AtomicU64::new(0);

pub(super) static STATE: OnceLock<abi::SlReflexGetState> = OnceLock::new();

/// Which part of its frames the card worked, by the driver's report of the last
/// ones; `None`: there is none.
fn busy() -> Option<f32> {
    let ask = STATE.get()?;
    // (12 KiB, once in some sixty frames.)
    let mut state = Box::<abi::ReflexState>::default();
    // SAFETY: a structure of the version it names, to fill.
    if unsafe { ask(&mut *state) } != abi::RESULT_OK || !state.latency_report_available {
        return None;
    }
    part(state.frame_report.iter().map(|r| (r.frame_id, r.gpu_active_render_time_us, r.gpu_frame_time_us)))
}

/// Of the last frames ([`WINDOW`] at most): number, how long the card worked, and
/// how long it took from the end of the one before to the end of this one.
fn part(frames: impl Iterator<Item = (u64, u32, u32)>) -> Option<f32> {
    // A frame of a tenth of a second or more is a hitch and says nothing.
    let sound = frames.filter(|&(number, worked, took)| number != 0 && worked != 0 && (1_000..100_000).contains(&took));
    let (count, worked, took) = sound.fold((0u32, 0u64, 0u64), |(n, a, b), (_, worked, took)| (n + 1, a + u64::from(worked.min(took)), b + u64::from(took)));
    (count >= 16).then(|| worked as f32 / took as f32)
}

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
        (judge.tick(behind, busy), judge.holds)
    };
    if let Some(on) = change {
        RESTS.store(!on, Relaxed);
        tracing::info!(on, "reflex: holds frames, or rests while the graphics card has time to spare");
    }
    count(holds);
    holds
}

/// One more frame for the minute's line.
pub(super) fn count(holds: bool) {
    FRAMES.fetch_add(1, Relaxed);
    RESTED.fetch_add(u64::from(!holds), Relaxed);
}

/// The driver held a frame this long.
pub(super) fn held(us: u64) {
    HELD_US.fetch_add(us, Relaxed);
}

/// The minute's line; `None`: Reflex was asked for no frame.
pub(crate) fn line() -> Option<String> {
    let [frames, rested, us] = [&FRAMES, &RESTED, &HELD_US].map(|sum| sum.swap(0, Relaxed));
    let text = text(frames, rested, us)?;
    Some(match busy() {
        Some(part) => format!("{text}; the card works {:.0} % of a frame", part * 100.0),
        None => format!("{text}; the driver does not say how busy the card is"),
    })
}

fn text(frames: u64, rested: u64, us: u64) -> Option<String> {
    let held = frames.checked_sub(rested).filter(|_| frames != 0)?;
    let each = us as f64 / held.max(1) as f64 / 1e3;
    Some(format!("Reflex, last 60 s: {frames} frames, {held} with it on (held {each:.1} ms each), {rested} without because the card had time to spare"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(judge: &mut Judge, frames: u32, behind: bool, busy: Option<f32>) -> Vec<bool> {
        (0..frames).filter_map(|_| judge.tick(behind, || busy)).collect()
    }

    #[test]
    fn with_the_card_at_its_limit_reflex_never_lets_go() {
        // An hour of it, whatever the queue looks like; nor without a report.
        for busy in [Some(0.97), Some(0.85), None] {
            for behind in [true, false] {
                assert_eq!(run(&mut Judge::new(), 200_000, behind, busy), Vec::<bool>::new(), "{busy:?}");
            }
        }
    }

    #[test]
    fn it_rests_while_the_processor_is_the_limit_and_is_back_at_once() {
        let mut judge = Judge::new();
        assert_eq!(run(&mut judge, WINDOW * LOOKS - 1, false, Some(0.6)), Vec::<bool>::new(), "not for a moment's rest");
        assert_eq!(run(&mut judge, 1, false, Some(0.6)), [false]);
        assert_eq!(run(&mut judge, 100_000, false, Some(0.6)), Vec::<bool>::new());
        // Frames queue up: back within six of them, and it stays.
        assert_eq!(run(&mut judge, LATE - 1, true, Some(0.6)), Vec::<bool>::new());
        assert_eq!(run(&mut judge, 1, true, Some(0.6)), [true]);
        assert_eq!(run(&mut judge, 100_000, true, Some(0.95)), Vec::<bool>::new());
        // Or the report says so first.
        run(&mut judge, WINDOW * LOOKS, false, Some(0.5));
        assert!(!judge.holds);
        assert_eq!(run(&mut judge, WINDOW, false, Some(0.93)), [true]);
        // One busy look between begins the count anew.
        assert_eq!(run(&mut judge, WINDOW * 2, false, Some(0.5)), Vec::<bool>::new());
        assert_eq!(run(&mut judge, WINDOW, false, Some(0.95)), Vec::<bool>::new());
        assert_eq!(run(&mut judge, WINDOW * 2, false, Some(0.5)), Vec::<bool>::new());
    }

    #[test]
    fn the_part_is_of_sound_frames_only() {
        let frames = |n: u64, worked, took| (1..=n).map(move |number| (number, worked, took));
        assert_eq!(part(frames(20, 8_000, 16_000)), Some(0.5));
        assert_eq!(part(frames(15, 8_000, 16_000)), None, "too few");
        assert_eq!(part(frames(20, 8_000, 16_000).chain([(0, 9, 9), (30, 0, 16_000), (31, 90_000, 400_000)])), Some(0.5));
        assert_eq!(part(frames(20, 17_000, 16_000)), Some(1.0));
    }

    #[test]
    fn the_minute_says_what_was_held() {
        assert_eq!(text(0, 0, 0), None);
        assert!(text(1000, 1000, 0).unwrap().contains(" 0 with it on (held 0.0 ms each), 1000 without"));
        assert!(text(1000, 200, 4_160_000).unwrap().contains(" 800 with it on (held 5.2 ms each), 200 without"));
    }
}
