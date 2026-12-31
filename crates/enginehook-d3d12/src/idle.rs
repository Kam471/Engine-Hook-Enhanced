//! When what was replaced may be given back: after a while, and only once the
//! card is through with every list that may use it.
//!
//! From EngineHook Revamped 0.1.4 (Volteone and contributors, GPL-3.0-or-later).

use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use enginehook_core::resources::QueueUse;

use crate::console::queue::RetireClocks;

/// The card's clocks, for [`Left`].
static ORDER: OnceLock<Arc<dyn RetireClocks>> = OnceLock::new();

/// Said once, as soon as there is a device.
pub fn order_is(order: Arc<dyn RetireClocks>) {
    let _ = ORDER.set(order);
}

/// How long what was replaced is kept at least.
const GONE: Duration = Duration::from_secs(5);

/// What was replaced while lists on their way may still use it. It goes after a
/// while, and never before the card is through with every list that was recorded
/// until it was replaced: while the driver compiles or a load holds the title up,
/// lists wait on the card for longer than any while.
pub struct Left<T>(Vec<(Instant, Option<QueueUse>, T)>);

impl<T> Default for Left<T> {
    fn default() -> Self {
        Left::new()
    }
}

impl<T> Left<T> {
    pub const fn new() -> Self {
        Left(Vec::new())
    }

    pub fn push(&mut self, one: T) {
        self.0.push((Instant::now(), ORDER.get().map(|order| order.issued_all()), one));
    }

    /// Drops what nothing uses any more.
    pub fn sweep(&mut self) {
        drop(self.done());
    }

    /// Takes out what nothing uses any more, for who drops it without a lock or has
    /// to give it back in its own way.
    pub fn done(&mut self) -> Vec<T> {
        self.go(Instant::now(), ORDER.get().map(|order| &**order))
    }

    fn go(&mut self, now: Instant, order: Option<&dyn RetireClocks>) -> Vec<T> {
        let old = |since: Instant| now.saturating_duration_since(since) >= GONE;
        if !self.0.iter().any(|&(since, ..)| old(since)) {
            return Vec::new();
        }
        let through = order.map(|order| order.retired_all());
        let (gone, stays) = std::mem::take(&mut self.0).into_iter().partition(|(since, used, _)| {
            let done = match (used, &through) {
                (Some(used), Some(through)) => used.passed(through),
                _ => true,
            };
            old(*since) && done
        });
        self.0 = stays;
        gone.into_iter().map(|(.., one)| one).collect()
    }
}

#[cfg(test)]
mod tests;
