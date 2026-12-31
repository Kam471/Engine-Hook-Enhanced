//! Whether RAM or commit is short now, for those who can do with less.
//!
//! The memory watch reads both once a second ([`super::memory_watch`]) and tells
//! them here; whoever asks pays one load. On a PC with room nothing here ever
//! turns on. Two steps, each with a band so that it does not flicker:
//!
//! - **Short** ([`host`]): a pipeline the title only asks for ahead is compiled
//!   and let go of instead of kept
//!   ([`crate::pipeline::prepare::deferred::let_go`]). A first session keeps tens
//!   of thousands of them otherwise, 4 GiB and more.
//! - **Nearly out** ([`nearly_out`]): graphics memory that is only kept in case
//!   it is needed again goes back too, for Windows counts it as commit: the empty
//!   blocks of the heap reserve and the content the title let go of.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use enginehook_core::budget::GAUGE;

use super::memory_watch::System;

const GIB: u64 = 1 << 30;

/// Below the first figure it begins, from the second on it is over.
#[derive(Clone, Copy)]
struct Band {
    begins: u64,
    over: u64,
}

/// Free RAM of a PC that is short. Windows takes pages from running programs
/// from about 1 GiB on ([`super::memory_watch::RAM_LOW`]).
const RAM: Band = Band { begins: 2 * GIB, over: 3 * GIB };
/// Commit left of a PC that is short: above the largest load burst measured
/// (3.6 GiB) and the watch's own warning.
const COMMIT: Band = Band { begins: 6 * GIB, over: 8 * GIB };
/// Commit left when a single load burst may reach the limit.
const LAST: Band = Band { begins: 3 * GIB, over: 4 * GIB };

impl Band {
    fn holds(self, was: bool, left: u64) -> bool {
        left < if was { self.over } else { self.begins }
    }
}

static SHORT: AtomicBool = AtomicBool::new(false);
static NEARLY_OUT: AtomicBool = AtomicBool::new(false);

/// Whether RAM or commit is short.
#[inline]
pub(crate) fn host() -> bool {
    SHORT.load(Relaxed)
}

/// Whether the commit limit is near.
#[inline]
pub(crate) fn nearly_out() -> bool {
    NEARLY_OUT.load(Relaxed)
}

/// (short, nearly out) after one reading. A figure the system refused (its
/// total is 0) says nothing.
fn next(was: (bool, bool), s: &System) -> (bool, bool) {
    let ram = s.ram != 0 && RAM.holds(was.0, s.ram_free);
    let commit = s.commit_limit != 0 && COMMIT.holds(was.0, s.commit_left);
    (ram || commit, s.commit_limit != 0 && LAST.holds(was.1, s.commit_left))
}

/// The watch's reading. A change is one line in the log.
pub(super) fn read(s: &System) {
    let was = (host(), nearly_out());
    let now = next(was, s);
    if now == was {
        return;
    }
    SHORT.store(now.0, Relaxed);
    NEARLY_OUT.store(now.1, Relaxed);
    GAUGE.keep_nothing(now.1);
    let gib = super::memory_line::gib;
    enginehook_contract::elog!(
        perf,
        info,
        "memory saving: pipelines asked for ahead are {}, spare graphics memory is {} (RAM free {:.1} GiB, commit left {:.1} GiB)",
        if now.0 { "compiled and let go of" } else { "kept" },
        if now.1 { "given back" } else { "kept" },
        gib(s.ram_free),
        gib(s.commit_left)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pc(ram_free: u64, commit_left: u64) -> System {
        System { ram: 32 * GIB, ram_free, commit_limit: 64 * GIB, commit_left, ..System::default() }
    }

    #[test]
    fn a_pc_with_room_saves_nothing() {
        assert_eq!(next((false, false), &pc(2 * GIB, 6 * GIB)), (false, false));
        assert_eq!(next((false, false), &System::default()), (false, false), "nothing was read");
    }

    #[test]
    fn either_ram_or_commit_makes_it_short() {
        assert_eq!(next((false, false), &pc(2 * GIB - 1, 40 * GIB)), (true, false));
        assert_eq!(next((false, false), &pc(20 * GIB, 6 * GIB - 1)), (true, false));
        assert_eq!(next((false, false), &pc(20 * GIB, 3 * GIB - 1)), (true, true));
    }

    #[test]
    fn it_ends_only_past_the_band() {
        assert_eq!(next((true, true), &pc(3 * GIB - 1, 4 * GIB - 1)), (true, true));
        assert_eq!(next((true, true), &pc(3 * GIB, 4 * GIB)), (true, false), "commit is short still");
        assert_eq!(next((true, false), &pc(3 * GIB, 8 * GIB)), (false, false));
    }
}
