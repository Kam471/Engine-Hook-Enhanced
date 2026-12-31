//! Memory Windows could not promise at once, asked for again for a short
//! while.
//!
//! A program that commits memory gets a promise backed by RAM plus page file.
//! A page file that Windows manages grows when the promises come near the
//! limit, and that takes a moment: a request in between fails with
//! `ERROR_COMMITMENT_LIMIT` ("The paging file is too small for this operation
//! to complete") although a moment later it would not. So a refusal for that
//! reason alone is asked again every [`PAUSE`] for at most [`MOST`]; any other
//! one ends at once. The caller's named stop is the same as before.
//!
//! The first request costs what it did: everything here is behind its failure.

use std::ffi::c_void;
use std::time::{Duration, Instant};

/// Between two requests.
pub const PAUSE: Duration = Duration::from_millis(50);
/// After this no new request is made. A growing page file takes a fraction of
/// it; a full one must not hold the game's stop back for long.
pub const MOST: Duration = Duration::from_secs(2);

/// `ERROR_COMMITMENT_LIMIT`.
const COMMITMENT_LIMIT: i32 = 1455;

/// The clock of a wait; tests have their own.
pub trait Clock {
    /// Time since a fixed moment.
    fn now(&self) -> Duration;
    fn sleep(&self, time: Duration);
}

/// The system's.
pub struct Real(Instant);

impl Real {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self(Instant::now())
    }
}

impl Clock for Real {
    fn now(&self) -> Duration {
        self.0.elapsed()
    }

    fn sleep(&self, time: Duration) {
        std::thread::sleep(time);
    }
}

/// Why a request was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused<E> {
    /// For lack of promised memory: a moment later it may be there.
    Commit(E),
    /// For anything else.
    Other(E),
}

/// How a wait ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Waited<T, E> {
    pub answer: Result<T, E>,
    /// Requests made after the refused one.
    pub tries: u32,
    pub time: Duration,
}

/// Asks again after a refusal for lack of promised memory (`first`), until it
/// is granted, refused for another reason, or [`MOST`] is over.
#[cold]
pub fn ask_again<T, E>(clock: &impl Clock, first: E, mut ask: impl FnMut() -> Result<T, Refused<E>>) -> Waited<T, E> {
    let from = clock.now();
    let (mut answer, mut tries) = (Err(first), 0);
    while clock.now().saturating_sub(from) < MOST {
        clock.sleep(PAUSE);
        tries += 1;
        match ask() {
            Err(Refused::Commit(why)) => answer = Err(why),
            Err(Refused::Other(why)) => {
                answer = Err(why);
                break;
            }
            Ok(made) => {
                answer = Ok(made);
                break;
            }
        }
    }
    Waited { answer, tries, time: clock.now().saturating_sub(from) }
}

/// Runs `ask`, a system call that commits `bytes` for `what` and answers null
/// when it fails, with the reason as the thread's last error; asks again as
/// the module says. Null: refused for good.
#[inline]
pub fn pages(what: &'static str, bytes: usize, ask: impl Fn() -> *mut c_void) -> *mut c_void {
    let at = ask();
    if at.is_null() { refused(what, bytes, &ask) } else { at }
}

#[cold]
#[inline(never)]
fn refused(what: &'static str, bytes: usize, ask: &dyn Fn() -> *mut c_void) -> *mut c_void {
    let why = last_error();
    let waited = after_refusal(&Real::new(), why, ask, last_error);
    crate::elog!(perf, warn, "{}", line(what, bytes, &waited));
    waited.answer.unwrap_or(std::ptr::null_mut())
}

fn last_error() -> i32 {
    std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

/// [`refused`] on a given clock and a given source of the reason.
fn after_refusal(clock: &impl Clock, why: i32, ask: &dyn Fn() -> *mut c_void, last_error: impl Fn() -> i32) -> Waited<*mut c_void, i32> {
    if why != COMMITMENT_LIMIT {
        return Waited { answer: Err(why), tries: 0, time: Duration::ZERO };
    }
    ask_again(clock, why, || {
        let at = ask();
        if !at.is_null() {
            return Ok(at);
        }
        Err(match last_error() {
            COMMITMENT_LIMIT => Refused::Commit(COMMITMENT_LIMIT),
            other => Refused::Other(other),
        })
    })
}

fn line(what: &str, bytes: usize, waited: &Waited<*mut c_void, i32>) -> String {
    let (kib, ms) = (bytes.div_ceil(1024), waited.time.as_millis());
    let tries = waited.tries;
    match waited.answer {
        Ok(_) => format!(
            "Windows had no memory left to promise for {kib} KiB of {what} and gave it after {ms} ms, at request {}: \
             its page file grew or another program gave memory back",
            tries + 1
        ),
        Err(COMMITMENT_LIMIT) => format!(
            "Windows has no memory left to promise for {kib} KiB of {what}, asked for {ms} ms, {} requests: RAM and page \
             file are full. What helps: close other programs, keep room free on the disk with the page file, and let \
             Windows manage its size",
            tries + 1
        ),
        Err(code) => format!("Windows refused {kib} KiB of {what}: error {code}, after {ms} ms, {} requests", tries + 1),
    }
}

#[cfg(test)]
mod tests;
