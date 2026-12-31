//! The notices of the achievements, for a while, beside the counter as every
//! other notice ([`super::overlay`]): one for each that is unlocked now, and
//! one for all those the loaded save already had. Told by a worker of the
//! achievements (`enginehook_hle::modules::achievements::tell`); the present
//! asks one relaxed load while there is none.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use enginehook_settings::hud::Notice;

/// How long one stays: a notice nobody waits for has to be found first.
pub const STAYS: Duration = Duration::from_secs(8);
/// How long the one of the save stays after the last it counts: the title
/// reports what a save holds one at a time, up to ten seconds apart.
pub const COUNTS: Duration = Duration::from_secs(15);
/// The most at once; of more, the newest.
const MOST: usize = 4;

/// When the last of those up goes, in milliseconds of this module's clock (0:
/// none is up).
static UNTIL_MS: AtomicU64 = AtomicU64::new(0);
/// Those up, each with the time it goes. Never locked by the present.
static UP: Mutex<Vec<(u64, Notice)>> = Mutex::new(Vec::new());

fn now_ms() -> u64 {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    EPOCH.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// Shows that achievement `id` is unlocked; `found`: the loaded save had it.
pub fn tell(id: u32, found: bool) {
    let mut up = UP.lock().unwrap_or_else(|e| e.into_inner());
    add(&mut up, id, found, now_ms());
    enginehook_settings::hub::achievement_unlocked();
    UNTIL_MS.store(up.iter().map(|(until, _)| *until).max().unwrap_or(0), Relaxed);
}

fn add(up: &mut Vec<(u64, Notice)>, id: u32, found: bool, now: u64) {
    up.retain(|(until, _)| now < *until);
    if !found {
        up.push((now + STAYS.as_millis() as u64, Notice::Unlocked { id }));
    } else {
        let until = now + COUNTS.as_millis() as u64;
        match up.iter_mut().find_map(|(at, notice)| if let Notice::Found { count } = notice { Some((at, count)) } else { None }) {
            Some((at, count)) => (*at, *count) = (until, *count + 1),
            None => up.push((until, Notice::Found { count: 1 })),
        }
    }
    if up.len() > MOST {
        up.remove(0);
    }
}

/// Whether one is up. On the present.
pub(super) fn shows() -> bool {
    let until = UNTIL_MS.load(Relaxed);
    if until == 0 {
        return false;
    }
    if now_ms() < until {
        return true;
    }
    // One told meanwhile wrote its own time: that one stays.
    let _ = UNTIL_MS.compare_exchange(until, 0, Relaxed, Relaxed);
    false
}

/// Those up now, the oldest first. On the counter's worker.
pub(super) fn notices(out: &mut Vec<Notice>) {
    if shows() {
        listed(&UP.lock().unwrap_or_else(|e| e.into_inner()), now_ms(), out);
    }
}

fn listed(up: &[(u64, Notice)], now: u64, out: &mut Vec<Notice>) {
    out.extend(up.iter().filter(|(until, _)| now < *until).map(|(_, notice)| notice.clone()));
}

#[cfg(test)]
mod tests {
    use super::*;

    const STAY: u64 = STAYS.as_millis() as u64;
    const COUNT: u64 = COUNTS.as_millis() as u64;

    fn shown(up: &[(u64, Notice)], now: u64) -> Vec<Notice> {
        let mut out = Vec::new();
        listed(up, now, &mut out);
        out
    }

    #[test]
    fn a_notice_stays_a_while_and_the_newest_are_shown() {
        let mut up = Vec::new();
        add(&mut up, 7, false, 100);
        add(&mut up, 9, false, 200);
        assert_eq!(shown(&up, 200), [Notice::Unlocked { id: 7 }, Notice::Unlocked { id: 9 }]);
        assert_eq!(shown(&up, 100 + STAY), [Notice::Unlocked { id: 9 }]);
        assert!(shown(&up, 200 + STAY).is_empty());
        for id in 1..=6 {
            add(&mut up, id, false, 300 + STAY);
        }
        assert_eq!(shown(&up, 300 + STAY), [3, 4, 5, 6].map(|id| Notice::Unlocked { id }), "the old ones are gone, the newest stay");
    }

    #[test]
    fn what_the_save_had_is_one_notice_that_counts() {
        let mut up = Vec::new();
        // 28 of them as a real start reports them, about one a second, and one unlocked meanwhile.
        for n in 0..28 {
            add(&mut up, n + 1, true, u64::from(n) * 1000);
            assert_eq!(shown(&up, u64::from(n) * 1000)[0], Notice::Found { count: n + 1 });
            if n == 20 {
                add(&mut up, 54, false, 20_000);
            }
        }
        assert_eq!(shown(&up, 27_000), [Notice::Found { count: 28 }, Notice::Unlocked { id: 54 }]);
        assert_eq!(shown(&up, 27_000 + COUNT - 1), [Notice::Found { count: 28 }]);
        assert!(shown(&up, 27_000 + COUNT).is_empty());
        add(&mut up, 30, true, 27_000 + COUNT);
        assert_eq!(shown(&up, 27_000 + COUNT), [Notice::Found { count: 1 }], "another save counts anew");
    }

    #[test]
    fn nothing_shows_before_the_first() {
        // The one test that tells: the statics are the process's.
        assert!(!shows());
        tell(7, false);
        tell(8, true);
        assert!(shows());
        let mut out = Vec::new();
        notices(&mut out);
        assert_eq!(out, [Notice::Unlocked { id: 7 }, Notice::Found { count: 1 }]);
    }
}
