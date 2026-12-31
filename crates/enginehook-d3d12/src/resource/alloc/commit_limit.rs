//! A D3D12 memory request Windows refused although only its promise was
//! missing, RAM plus page file: every heap counts there, on the card or not.
//! The page file may still grow, so the request is asked again for a short
//! while ([`commit_wait`]).

use std::time::Duration;

use enginehook_contract::commit_wait::{Real, Refused, Waited, ask_again};

/// A request that was asked again, for the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::resource) struct Told {
    left: u64,
    tries: u32,
    time: Duration,
    worked: bool,
}

impl std::fmt::Display for Told {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Windows had {} MiB left to promise (RAM plus page file): asked again {} times in {} ms, {}.",
            self.left >> 20,
            self.tries,
            self.time.as_millis(),
            if self.worked { "then it was given" } else { "RAM and page file are full" }
        )
    }
}

/// Whether `left` is what the request for `bytes` lacks. `None`: not told.
fn short(bytes: u64, left: Option<u64>) -> Option<u64> {
    left.filter(|left| *left < bytes)
}

/// What Windows can still promise.
fn left() -> Option<u64> {
    #[cfg(test)]
    if let Some(left) = tests::LEFT.get() {
        return Some(left);
    }
    let system = crate::machine::memory::memory_watch::system();
    (system.commit_limit != 0).then_some(system.commit_left)
}

/// After the refusal `first` of a request for `bytes`: with less left to
/// promise, `ask` until it is given, refused for another reason or the time
/// is over; else `first`, and nothing to tell.
#[cold]
pub(in crate::resource) fn again<T, E>(bytes: u64, first: E, ask: impl Fn() -> Result<T, Refused<E>>) -> (Result<T, E>, Option<Told>) {
    let Some(left) = short(bytes, left()) else { return (Err(first), None) };
    let Waited { answer, tries, time } = ask_again(&Real::new(), first, ask);
    let worked = answer.is_ok();
    (answer, Some(Told { left, tries, time, worked }))
}

#[cfg(test)]
pub(super) mod tests {
    use std::cell::Cell;

    use super::*;

    thread_local! {
        /// What this thread's refused requests read as left to promise.
        pub(in crate::resource) static LEFT: Cell<Option<u64>> = const { Cell::new(None) };
    }

    #[test]
    fn a_request_is_asked_again_only_past_the_commit_limit() {
        assert_eq!(short(64, Some(63)), Some(63));
        assert_eq!(short(64, Some(64)), None, "a full card, not a full page file");
        assert_eq!(short(64, None), None, "not told");
        LEFT.set(Some(64));
        assert_eq!(again(64, "full", || Ok::<(), _>(())), (Err("full"), None), "not asked");
        LEFT.set(Some(63));
        let (answer, told) = again(64, "full", || Ok::<_, Refused<&str>>(7));
        assert!(answer == Ok(7) && told.is_some_and(|told| told.worked && told.tries == 1));
        LEFT.set(None);
    }

    #[test]
    fn the_text_says_what_was_left_and_how_it_ended() {
        let told = Told { left: 12 << 20, tries: 6, time: Duration::from_millis(300), worked: true };
        assert_eq!(
            told.to_string(),
            "Windows had 12 MiB left to promise (RAM plus page file): asked again 6 times in 300 ms, then it was given."
        );
        assert!(Told { worked: false, ..told }.to_string().ends_with("RAM and page file are full."));
    }
}
