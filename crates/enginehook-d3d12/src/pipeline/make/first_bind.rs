//! The bind of a host pipeline, as the card needs it: on NVIDIA the first bind
//! of each is one thread's alone (`first_bind/alone.rs`), on every other card
//! the bind and nothing else.

mod alone;

/// What one title object knows of its binds; `None` on a card where a first
/// bind is like every other ([`crate::gpu_build::Card::first_bind_alone`]).
/// Asked once, when the object is made: a bind tests this one pointer.
pub(crate) struct FirstBinds(Option<Box<alone::FirstBinds>>);

impl FirstBinds {
    /// Those the card needs.
    pub(crate) fn of_card() -> Self {
        Self(crate::gpu_build::card().first_bind_alone.then(Box::default))
    }

    /// Runs `bind`, which binds the pipeline at address `host`.
    #[inline]
    pub(crate) fn run(&self, host: usize, bind: impl FnOnce()) {
        match &self.0 {
            None => bind(),
            Some(binds) => binds.run(host, bind),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu_build::{NVIDIA, with_each_card};

    #[test]
    fn a_bind_runs_once_on_every_card_and_only_nvidias_is_watched() {
        with_each_card(|card| {
            let binds = FirstBinds::of_card();
            assert_eq!(binds.0.is_some(), card.vendor == NVIDIA.vendor);
            let ran = std::cell::Cell::new(0);
            (0..3).for_each(|_| binds.run(0x1000, || ran.set(ran.get() + 1)));
            assert_eq!(ran.get(), 3);
        });
    }
}
