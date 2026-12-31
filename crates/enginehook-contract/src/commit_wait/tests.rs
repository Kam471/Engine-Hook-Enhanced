//! The wait on a made-up clock and allocator, and the real call where it
//! cannot be granted.

use std::cell::{Cell, RefCell};

use super::*;

/// Sleeps by moving its hands.
#[derive(Default)]
struct Fake {
    now: Cell<Duration>,
    slept: RefCell<Vec<Duration>>,
}

impl Clock for Fake {
    fn now(&self) -> Duration {
        self.now.get()
    }

    fn sleep(&self, time: Duration) {
        self.now.set(self.now.get() + time);
        self.slept.borrow_mut().push(time);
    }
}

/// An allocator with a last error, that grants its request number `granted`.
struct Pages {
    granted: Option<u32>,
    asked: Cell<u32>,
    error: Cell<i32>,
    /// The reason of the refusal number .1 and later is .0.
    turns: Option<(i32, u32)>,
}

const MADE: *mut c_void = 0x1000 as *mut c_void;

impl Pages {
    fn new(granted: Option<u32>) -> Self {
        Self { granted, asked: Cell::new(0), error: Cell::new(0), turns: None }
    }

    fn ask(&self) -> *mut c_void {
        let number = self.asked.get() + 1;
        self.asked.set(number);
        if self.granted == Some(number) {
            return MADE;
        }
        self.error.set(self.turns.filter(|(_, from)| number >= *from).map_or(COMMITMENT_LIMIT, |(why, _)| why));
        std::ptr::null_mut()
    }

    /// The first request and what follows its refusal.
    fn run(&self, clock: &Fake) -> Waited<*mut c_void, i32> {
        assert!(self.ask().is_null(), "refused first");
        after_refusal(clock, self.error.get(), &|| self.ask(), || self.error.get())
    }
}

#[test]
fn it_is_given_while_the_page_file_grows() {
    let (clock, pages) = (Fake::default(), Pages::new(Some(7)));
    let waited = pages.run(&clock);
    assert_eq!(waited, Waited { answer: Ok(MADE), tries: 6, time: 6 * PAUSE });
    assert_eq!(pages.asked.get(), 7, "not asked again once given");
    assert_eq!(*clock.slept.borrow(), [PAUSE; 6]);
    let line = line("streamed content", 4 << 20, &waited);
    assert!(line.contains("4096 KiB of streamed content") && line.contains("after 300 ms, at request 7"), "{line}");
}

#[test]
fn a_full_page_file_ends_the_wait() {
    let (clock, pages) = (Fake::default(), Pages::new(None));
    let waited = pages.run(&clock);
    assert_eq!(waited, Waited { answer: Err(COMMITMENT_LIMIT), tries: 40, time: MOST });
    assert_eq!(pages.asked.get(), 41);
    assert!(line("a heap", 1, &waited).contains("1 KiB of a heap, asked for 2000 ms, 41 requests: RAM and page file are full"));
}

#[test]
fn another_reason_is_never_waited_for() {
    const INVALID_ADDRESS: i32 = 487;
    let (clock, mut pages) = (Fake::default(), Pages::new(None));
    pages.turns = Some((INVALID_ADDRESS, 1));
    let waited = pages.run(&clock);
    assert_eq!(waited, Waited { answer: Err(INVALID_ADDRESS), tries: 0, time: Duration::ZERO });
    assert_eq!((pages.asked.get(), clock.slept.borrow().len()), (1, 0));
    // The reason changes on the way.
    let (clock, mut pages) = (Fake::default(), Pages::new(None));
    pages.turns = Some((INVALID_ADDRESS, 3));
    let waited = pages.run(&clock);
    assert_eq!((waited.answer, waited.tries), (Err(INVALID_ADDRESS), 2));
    assert!(line("a heap", 1, &waited).contains("error 487"));
}

/// A slow request counts too: the bound is time, not a number of requests.
#[test]
fn slow_requests_do_not_stretch_the_wait() {
    let clock = Fake::default();
    let waited = ask_again(&clock, (), || {
        clock.now.set(clock.now.get() + Duration::from_millis(700));
        Err::<(), _>(Refused::Commit(()))
    });
    assert_eq!((waited.answer, waited.tries, waited.time), (Err(()), 3, Duration::from_millis(2_250)));
}

/// What Windows says of a request larger than any RAM and page file is the
/// reason this module waits for.
#[cfg(windows)]
#[test]
fn windows_names_the_reason() {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualAlloc(at: *const c_void, bytes: usize, kind: u32, protect: u32) -> *mut c_void;
    }
    const RESERVE_AND_COMMIT: u32 = 0x3000;
    const READ_WRITE: u32 = 4;
    // SAFETY: a fresh allocation, no address asked; 16 TiB is never granted.
    let at = unsafe { VirtualAlloc(std::ptr::null(), 16 << 40, RESERVE_AND_COMMIT, READ_WRITE) };
    assert_eq!((at.is_null(), last_error()), (true, COMMITMENT_LIMIT));
}

#[test]
fn a_granted_request_is_asked_once() {
    let asked = Cell::new(0);
    let at = pages("a test", 1, || {
        asked.set(asked.get() + 1);
        MADE
    });
    assert_eq!((at, asked.get()), (MADE, 1));
}
