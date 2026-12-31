//! How many pictures the window was given, the generated ones among them: with
//! Frame Generation the overlay shows this rate beside the title's own.
//!
//! Counted where a `Present` was made ([`super::PresentCall::make`]), never
//! worked out from the multiplier that was chosen: a picture left out for being
//! late is not in it. Streamline shows the generated ones inside the one call and
//! says how many there were.
//!
//! From EngineHook Revamped 0.1.4 (Volteone and contributors, GPL-3.0-or-later).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

static SHOWN: AtomicU64 = AtomicU64::new(0);

/// What the rate is taken over.
const OVER: Duration = Duration::from_secs(1);
/// A shorter time says no rate.
const LEAST: Duration = Duration::from_millis(200);

/// One `Present` gave the window so many pictures.
#[inline]
pub(super) fn add(pictures: u32) {
    SHOWN.fetch_add(u64::from(pictures), Relaxed);
}

/// The rate of the last second, for whoever asks a few times in one.
#[derive(Default)]
pub(crate) struct Rate {
    readings: VecDeque<(Instant, u64)>,
}

impl Rate {
    /// Pictures a second on the window; `None`: Frame Generation is off or
    /// rests, or this is the first look at it.
    pub(crate) fn now(&mut self) -> Option<f32> {
        if !crate::streamline::generation::generating() {
            self.readings.clear();
            return None;
        }
        self.read(Instant::now(), SHOWN.load(Relaxed))
    }

    fn read(&mut self, now: Instant, count: u64) -> Option<f32> {
        // Nobody asked for a while: what was before does not count.
        if self.readings.back().is_some_and(|&(last, _)| now.saturating_duration_since(last) > OVER) {
            self.readings.clear();
        }
        self.readings.push_back((now, count));
        while self.readings.get(1).is_some_and(|&(then, _)| now.saturating_duration_since(then) >= OVER) {
            self.readings.pop_front();
        }
        let &(then, before) = self.readings.front()?;
        let over = now.saturating_duration_since(then);
        (over >= LEAST).then(|| count.saturating_sub(before) as f32 / over.as_secs_f32())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_displayed_rate_is_what_the_window_was_given_in_the_last_second() {
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut rate = Rate::default();
        assert_eq!(rate.read(at(0), 1_000), None, "one reading is no rate");
        // 72 of the title's a second at 4x, with a tenth of them left out: not 288.
        for quarter in 1..=8 {
            let shown = rate.read(at(250 * quarter), 1_000 + 65 * quarter).expect("a rate");
            assert!((shown - 260.0).abs() < 0.01, "{shown}");
        }
        // It follows a change within a second.
        let slower: Vec<f32> = (1..=4).map(|quarter| rate.read(at(2_000 + 250 * quarter), 1_520 + 30 * quarter).expect("a rate")).collect();
        assert!(slower.windows(2).all(|two| two[1] < two[0]) && (slower[3] - 120.0).abs() < 0.01, "{slower:?}");
        // The overlay was hidden for a while.
        assert_eq!(rate.read(at(9_000), 5_000), None);
        assert_eq!(rate.read(at(9_250), 5_025), Some(100.0));
    }
}
