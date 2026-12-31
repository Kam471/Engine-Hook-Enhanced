//! Which creates of the title are answered "not yet".
//!
//! The title asks for some 50,000 pipelines and draws with a few thousand, so a
//! create may be answered "not yet" and made by the first draw that wants it,
//! which waits for it and is never left out. That is done only for a
//! create nobody waits for, of a pipeline an earlier session asked for, that
//! the driver has compiled ahead and that no session drew with. Everything
//! else is made at once: without a history that is every create.
//!
//! While RAM or commit is short ([`crate::machine::memory::short`]) a create nobody
//! waits for, of a pipeline no session drew with, is made at once and let go of
//! ([`let_go`]), and answered "not yet" too: the driver has its code, so the first
//! draw that wants it gets it without a compile, and the thousands no draw wants
//! take no memory.
//!
//! The adapter's seam `create/pipeline-deferred` runs the title's create
//! inside [`asked`]; the device's `0x2B0` slot asks [`not_yet`] once it has the
//! key of what is asked for, and answers `E_PENDING` with nothing written.
//!
//! The first draw that finds a create of the title still under way may run it
//! itself, but only for a pipeline the process holds ([`Ask::IfHeld`]): that
//! never waits for the driver.

use std::cell::Cell;
use std::sync::OnceLock;

/// The device's answer "not yet": `E_PENDING`.
pub const NOT_YET: i32 = 0x8000_000Au32 as i32;

/// What earlier sessions on this PC left, by pipeline key. Read at the start,
/// the same for the whole session.
pub trait History: Send + Sync {
    /// Whether a session has ended with its use written down.
    fn any(&self) -> bool;
    /// Whether an earlier session asked for this pipeline and this driver has
    /// compiled it ahead of the game.
    fn prepared(&self, key: u128) -> bool;
    /// Whether an earlier session drew with it.
    fn drawn(&self, key: u128) -> bool;
}

static HISTORY: OnceLock<&'static dyn History> = OnceLock::new();

/// Gives the history, once, before the title's first create. Until then there
/// is none, and every create is made at once.
pub fn join(history: &'static dyn History) {
    let _ = HISTORY.set(history);
}

/// How a create of the title is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Somebody waits for it, or a draw wants it.
    Now,
    /// The title posted it as a job and no draw wants it.
    MayWait,
    /// A draw wants it and can go on without: only what the process holds.
    IfHeld,
}

thread_local! {
    /// `None`: the device said "not yet".
    static ASKED: Cell<Option<Ask>> = const { Cell::new(Some(Ask::Now)) };
    /// The create that runs here keeps nothing ([`letting_go`]).
    static LETTING_GO: Cell<bool> = const { Cell::new(false) };
}

/// Runs `create`, the title's own create of one pipeline. Answers whether the
/// device said "not yet".
pub fn asked<R>(ask: Ask, create: impl FnOnce() -> R) -> (R, bool) {
    let before = ASKED.replace(Some(ask));
    let answer = create();
    (answer, ASKED.replace(before).is_none())
}

/// Whether the create that runs on this thread is to be answered "not yet". The
/// process does not hold its pipeline, `key`; `None`: it has no key.
pub fn not_yet(key: Option<u128>) -> bool {
    let leave = leave(ASKED.get(), HISTORY.get().copied(), key);
    if leave {
        ASKED.set(None);
    }
    leave
}

/// Whether the pipeline `key`, which the create on this thread is about to make,
/// is only made for the driver to have it. Then it is made in [`letting_go`] and
/// the create answered "not yet" ([`put_off`]).
pub(in crate::pipeline) fn let_go(key: u128) -> bool {
    only_made(ASKED.get(), crate::machine::memory::short::host(), HISTORY.get().copied(), key)
}

fn only_made(asked: Option<Ask>, short: bool, history: Option<&dyn History>, key: u128) -> bool {
    asked == Some(Ask::MayWait) && short && !history.is_some_and(|h| h.drawn(key))
}

/// Runs `make`, whose pipeline the process does not keep.
pub(in crate::pipeline) fn letting_go<R>(make: impl FnOnce() -> R) -> R {
    let before = LETTING_GO.replace(true);
    let made = make();
    LETTING_GO.set(before);
    made
}

/// Whether the pipeline made on this thread is not to be kept.
pub(in crate::pipeline) fn is_let_go() -> bool {
    LETTING_GO.get()
}

/// The create that runs on this thread is answered "not yet".
pub(in crate::pipeline) fn put_off() {
    ASKED.set(None);
}

fn leave(asked: Option<Ask>, history: Option<&dyn History>, key: Option<u128>) -> bool {
    match (asked, key) {
        (Some(Ask::IfHeld), _) => true,
        (Some(Ask::MayWait), Some(key)) => history.is_some_and(|h| h.any() && h.prepared(key) && !h.drawn(key)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Told {
        any: bool,
        prepared: bool,
        drawn: bool,
    }

    impl History for Told {
        fn any(&self) -> bool {
            self.any
        }
        fn prepared(&self, _: u128) -> bool {
            self.prepared
        }
        fn drawn(&self, _: u128) -> bool {
            self.drawn
        }
    }

    #[test]
    fn only_a_prepared_undrawn_pipeline_nobody_waits_for_is_left() {
        let mut left = Vec::new();
        for n in 0..16u32 {
            let bit = |at: u32| n >> at & 1 == 1;
            let told = Told { any: bit(0), prepared: bit(1), drawn: bit(2) };
            let ask = if bit(3) { Ask::MayWait } else { Ask::Now };
            if leave(Some(ask), Some(&told), Some(7)) {
                left.push(n);
            }
            assert!(!leave(Some(ask), Some(&told), None), "nothing is known of it");
            assert!(leave(Some(Ask::IfHeld), Some(&told), Some(7)), "whatever the history says");
        }
        assert_eq!(left, [0b1011]);
        assert!(!leave(Some(Ask::MayWait), None, Some(7)), "without a history");
        assert!(leave(Some(Ask::IfHeld), None, None));
    }

    #[test]
    fn only_while_memory_is_short_an_undrawn_pipeline_nobody_waits_for_is_let_go() {
        let told = |drawn| Told { any: false, prepared: false, drawn };
        assert!(only_made(Some(Ask::MayWait), true, None, 7), "a first session");
        assert!(only_made(Some(Ask::MayWait), true, Some(&told(false)), 7));
        assert!(!only_made(Some(Ask::MayWait), true, Some(&told(true)), 7), "drawn with before");
        assert!(!only_made(Some(Ask::MayWait), false, None, 7), "with room all are kept");
        assert!(!only_made(Some(Ask::Now), true, None, 7), "somebody waits");
        assert!(!is_let_go() && letting_go(is_let_go) && !is_let_go());
        assert_eq!(asked(Ask::MayWait, put_off), ((), true));
    }

    /// The one test that gives the process a history.
    #[test]
    fn the_answer_reaches_the_seam_and_no_other_create() {
        static TOLD: Told = Told { any: true, prepared: true, drawn: false };
        let one = || not_yet(Some(1));
        assert_eq!(asked(Ask::MayWait, one), (false, false), "no history");
        join(&TOLD);
        assert!(!one(), "outside a create of the title");
        assert_eq!(asked(Ask::MayWait, one), (true, true));
        assert_eq!(asked(Ask::IfHeld, one), (true, true));
        assert_eq!(asked(Ask::IfHeld, || ()), ((), false), "held: the device does not ask");
        assert_eq!(asked(Ask::Now, one), (false, false));
        // A create inside another has an answer of its own.
        assert_eq!(asked(Ask::MayWait, || asked(Ask::Now, one)), ((false, false), false));
        assert_eq!(asked(Ask::Now, || asked(Ask::MayWait, one)), ((true, true), false));
    }
}
