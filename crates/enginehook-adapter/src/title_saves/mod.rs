//! Seam `policy/title-saves`: before the title is told to suspend, a save it
//! is still making is waited for.
//!
//! The title hands a save over only when it is whole; until then nothing of
//! it is ours to finish. Its own shutdown waits for that ("a save is being
//! made"), its suspension does not: it stops the thread that makes the save.
//! So the player's way out asks first, with two answers of the title's own.
//!
//! A save is made by a job of the title's queue, one step a turn. The turn
//! comes only while the queue has work, but the question "has it work?" comes
//! in every update, paused or not, and again in every turn: that question is
//! where the answers are read, on the title's thread and under the title's
//! lock of the queue, and only while an end is under way. In play the hook
//! costs one read of a flag an update.

mod install;
#[cfg(test)]
mod tests;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use enginehook_contract::elog;
use enginehook_contract::refusal::{Refusal, stop};

pub use install::{audit, install};

/// Seam of the title's saves in the making.
pub const SEAM: &str = "policy/title-saves";

const UNRESOLVED: Refusal = Refusal::new("title-saves-hook-without-install");

/// The answer is in `al`.
type Queue = extern "system" fn() -> usize;
/// The answer is in `al`.
type Ask = extern "system" fn() -> u8;

/// The title's functions, set by `install` before the title starts.
static QUEUE: AtomicUsize = AtomicUsize::new(0);
static ASKS: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];

/// How long the title may take to answer at all (it is asked in every update;
/// a load that holds the updates holds the answer), and to finish the save.
const LIMITS: Limits = Limits { answer: Duration::from_secs(1), done: Duration::from_secs(10) };

#[derive(Clone, Copy, Debug)]
struct Limits {
    answer: Duration,
    done: Duration,
}

/// What came of the wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Waited {
    /// No save was being made.
    None,
    /// The title finished its save.
    Finished,
    /// It did not in time: the save before stays.
    Late,
    /// The title had no update: nothing is known.
    Silent,
}

/// The question to the title's thread and its last answer.
struct Question {
    asked: AtomicBool,
    /// A save is being made; `None` until the first answer.
    answer: Mutex<Option<bool>>,
    changed: Condvar,
}

impl Question {
    const fn new() -> Self {
        Self { asked: AtomicBool::new(false), answer: Mutex::new(None), changed: Condvar::new() }
    }

    /// On the title's thread, where it asks for its queue.
    fn answer(&self, busy: impl FnOnce() -> bool) {
        if !self.asked.load(Ordering::Acquire) {
            return;
        }
        // Asked before the lock is taken: the title's functions may wait for theirs.
        let busy = busy();
        *self.answer.lock().unwrap_or_else(|e| e.into_inner()) = Some(busy);
        self.changed.notify_all();
    }

    fn wait(&self, limits: Limits) -> Waited {
        let began = Instant::now();
        let mut answer = self.answer.lock().unwrap_or_else(|e| e.into_inner());
        *answer = None;
        self.asked.store(true, Ordering::Release);
        let mut saw_one = false;
        let waited = loop {
            match *answer {
                Some(false) => break if saw_one { Waited::Finished } else { Waited::None },
                Some(true) => saw_one = true,
                None => {}
            }
            let limit = if saw_one { limits.done } else { limits.answer };
            let Some(left) = limit.checked_sub(began.elapsed()).filter(|left| !left.is_zero()) else {
                break if saw_one { Waited::Late } else { Waited::Silent };
            };
            answer = self.changed.wait_timeout(answer, left).unwrap_or_else(|e| e.into_inner()).0;
        };
        self.asked.store(false, Ordering::Release);
        waited
    }
}

static QUESTION: Question = Question::new();

/// Waits, on a thread that is not the title's, until the title makes no save,
/// at most until the limits, and says in one line what came of it.
pub fn finish() {
    let began = Instant::now();
    let waited = QUESTION.wait(LIMITS);
    let ms = began.elapsed().as_millis() as u64;
    match waited {
        Waited::None => elog!(title, info, "title-saves: the title is making no save ({ms} ms)"),
        Waited::Finished => elog!(title, info, "title-saves: the title finished the save it was making ({ms} ms)"),
        Waited::Late => elog!(title, warn, "title-saves: the title was still making a save after {ms} ms; the save before it stays"),
        Waited::Silent => elog!(title, warn, "title-saves: the title had no update in {ms} ms; whether it was making a save is not known"),
    }
}

/// Whether the title is making a save, by its own two answers.
fn making_a_save() -> bool {
    ASKS.iter().any(|ask| {
        let ask = ask.load(Ordering::Acquire);
        if ask == 0 {
            stop(SEAM, UNRESOLVED);
        }
        // SAFETY: `install` stored the function whose whole first bytes it compared; it takes
        // nothing, answers in `al`, and this is a title thread.
        unsafe { std::mem::transmute::<usize, Ask>(ask)() != 0 }
    })
}

/// In place of the title's question whether its queue of saves has work.
extern "system" fn queue_asked() -> usize {
    let queue = QUEUE.load(Ordering::Acquire);
    if queue == 0 {
        stop(SEAM, UNRESOLVED);
    }
    // The title's lock of the queue is held here; it counts its owner's entries,
    // so the title's functions may take it again.
    QUESTION.answer(making_a_save);
    // SAFETY: `install` stored the way into the function as it was, of this signature.
    unsafe { std::mem::transmute::<usize, Queue>(queue)() }
}
