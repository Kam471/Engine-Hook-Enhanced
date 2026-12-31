//! Whether the game's files are all converted before play, or read from the
//! original archives when the title asks for them, with a small store of what
//! play asked for before. The player chooses in the launcher ([`CHOICE`]); from
//! EngineHook Revamped 0.1.3, where the choice was the other way about.
//!
//! - **Automatic** (no value): a finished conversion is used as it is; without
//!   one the original files are read.
//! - **A number of GiB**: the original files are read whatever is there; that
//!   many are kept.
//! - **`all`**: everything is converted first. What the stores lack all the
//!   same is read from the original files.
//!
//! No choice deletes anything, and a whole conversion counts as finished under
//! each of them, so that going back and forth converts nothing twice.

use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

static CHOSEN: OnceLock<Way> = OnceLock::new();
static CAN_LEARN: AtomicBool = AtomicBool::new(false);

/// Ends the version line of a stamp written while the original files are read:
/// its stores hold only what was asked for. A stamp without it is of a whole
/// conversion, as every earlier version wrote it.
pub const STREAMED_MARK: &str = " streamed";
/// The launcher's choice: a number of GiB, or `all`.
pub const CHOICE: &str = "ENGINEHOOK_TEXTURES";
/// The most GiB that can be kept.
const MOST: u64 = 32;
/// GiB kept without a number.
const USUAL: u64 = 8;

pub const GIB: u64 = 1 << 30;
pub const MAX_IMAGE: usize = 256 << 20;
/// Converted before one start: some tens of seconds of all processors.
pub const SESSION_BUDGET: u64 = 4 << 30;

/// How this process gets the game's data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Converted before play, all of it.
    Everything,
    /// From the original files, with a store of at most so many bytes.
    Streamed(u64),
}

/// The way `choice` asks for (pure). `whole`: a finished conversion of
/// everything is there. A value nobody knows counts as none.
pub fn way(choice: Option<&str>, whole: bool) -> Way {
    match choice.map(str::trim) {
        Some(all) if all.eq_ignore_ascii_case("all") => Way::Everything,
        Some(text) if text.parse::<u64>().is_ok_and(|gib| gib <= MOST) => Way::Streamed(text.parse::<u64>().unwrap_or(USUAL) * GIB),
        _ if whole => Way::Everything,
        _ => Way::Streamed(USUAL * GIB),
    }
}

/// Whether the store folder `root` holds a finished conversion of everything.
pub fn whole(root: &Path) -> bool {
    use super::texture_store::stamp;
    // The textures are converted last.
    stamp::store_dir(root).ok().and_then(|dir| std::fs::read_to_string(dir.join(stamp::STAMP)).ok()).is_some_and(|text| of_everything(&text))
}

/// Whether the stamp `text` is one of a whole conversion (pure).
fn of_everything(text: &str) -> bool {
    text.lines().next().is_some_and(|line| line.starts_with("version ") && !line.ends_with(STREAMED_MARK))
}

/// Decides for this process, before anything is converted or opened. `root`:
/// the folder of the converted stores. The first call counts.
pub fn decide(root: &Path) -> Way {
    *CHOSEN.get_or_init(|| way(std::env::var(CHOICE).ok().as_deref(), whole(root)))
}

/// Decided: what a store lacks is read from the original files, and no stop.
pub fn enabled() -> bool {
    CHOSEN.get().is_some()
}

/// Every texture and archive piece is converted before play.
pub fn everything() -> bool {
    CHOSEN.get() == Some(&Way::Everything)
}

/// The original files are read while playing.
pub fn streams() -> bool {
    matches!(CHOSEN.get(), Some(Way::Streamed(_)))
}

/// What a stamp's version line says of it.
pub(crate) fn mark() -> &'static str {
    if streams() { STREAMED_MARK } else { "" }
}

/// `stamp` as a whole conversion would write it (pure).
pub(crate) fn whole_stamp(stamp: &str) -> String {
    stamp.replacen(&format!("{STREAMED_MARK}\n"), "\n", 1)
}

/// The most bytes of converted textures.
pub fn limit() -> u64 {
    match CHOSEN.get() {
        Some(Way::Everything) => u64::MAX,
        Some(Way::Streamed(bytes)) => *bytes,
        None => 0,
    }
}

pub(crate) fn allow_learning(bytes: u64) {
    CAN_LEARN.store(enabled() && bytes.saturating_add(64 << 10) < limit(), Relaxed);
}

pub(crate) fn learn() -> bool {
    CAN_LEARN.load(Relaxed)
}

/// Reserve compressed bytes before queueing writes. Account for all concurrent
/// jobs, including writes the storage thread has not made visible yet.
pub(crate) struct Budget(AtomicU64);
impl Budget {
    pub(crate) fn new(max: u64, existing: u64, free: u64) -> Self {
        Self(AtomicU64::new(max.saturating_sub(existing)
            .min(free.saturating_sub(4 * GIB)).min(SESSION_BUDGET)))
    }

    pub(crate) fn reserve(&self, bytes: u64) -> bool {
        bytes != 0 && self.0.try_update(Relaxed, Relaxed, |left| left.checked_sub(bytes)).is_ok()
    }

    pub(crate) fn exhausted(&self) -> bool { self.0.load(Relaxed) == 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_player_opts_in_or_out_and_a_finished_conversion_is_kept_in_use() {
        assert_eq!(way(None, true), Way::Everything, "190 GB that are there are used");
        assert_eq!(way(None, false), Way::Streamed(8 * GIB), "and never asked for unasked");
        assert_eq!(way(Some("8"), true), Way::Streamed(8 * GIB));
        assert_eq!(way(Some(" 32 "), false), Way::Streamed(32 * GIB));
        assert_eq!(way(Some("0"), false), Way::Streamed(0));
        assert_eq!(way(Some("ALL"), false), Way::Everything);
        for wrong in ["33", "-1", "auto", ""] {
            assert_eq!(way(Some(wrong), true), way(None, true), "{wrong}");
            assert_eq!(way(Some(wrong), false), way(None, false), "{wrong}");
        }
    }

    #[test]
    fn a_stamp_says_whether_everything_was_converted() {
        let whole = "version 7 a\nimage x\nstore 1 a streamed\n";
        let streamed = "version 7 a streamed\nimage x\nstore 1 a streamed\n";
        assert!(of_everything(whole) && !of_everything(streamed) && !of_everything(""));
        assert_eq!(whole_stamp(streamed), whole);
        assert_eq!(whole_stamp("version 7 a\nimage x\n"), "version 7 a\nimage x\n");
    }

    #[test]
    fn budget_never_truncates_or_overcommits() {
        for (limit, used, free) in [(0,0,9*GIB), (GIB,2*GIB,9*GIB), (GIB,0,4*GIB)] {
            assert!(!Budget::new(limit, used, free).reserve(1));
        }
        let b = Budget::new(GIB, GIB-10, 8*GIB);
        assert!(!b.reserve(11));
        assert!(b.reserve(6));
        assert!(!b.reserve(5));
        assert!(b.reserve(4));
        assert!(b.exhausted());
        let b = Budget::new(8*GIB, 0, 19*GIB);
        assert!(b.reserve(SESSION_BUDGET));
        assert!(!b.reserve(1));
    }
    #[test]
    fn parallel_reservations_are_bounded() {
        let b = Budget::new(1_000, 0, 9*GIB);
        std::thread::scope(|scope| {
            let workers: Vec<_> = (0..8).map(|_| scope.spawn(|| {
                let mut n = 0;
                while b.reserve(5) { n += 5; }
                n
            })).collect();
            assert_eq!(workers.into_iter().map(|job| job.join().unwrap()).sum::<u64>(), 1_000);
        });
    }
}
