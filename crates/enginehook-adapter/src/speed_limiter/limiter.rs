//! When the title's driving holds the vehicle to the speed of the road, as
//! its PS5 build decides it. Plain values in, no title memory.

/// How long the limiter rests after its conditions failed, in milliseconds of
/// the title's time (row `wait`).
pub(super) const WAIT_MS: u32 = 1750;

/// The trigger pulled this far is past the notch: the player wants to go.
const PAST_THE_NOTCH: f32 = 0.88;

/// What the title knows as it works out the pedals of a frame.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pedals {
    /// Both from 0 to 1, after the title's own curve.
    pub accelerate: f32,
    pub brake: f32,
    /// The driving record lets effects and limiter be.
    pub may: bool,
    /// The driving state is busy with something of its own.
    pub busy: bool,
    /// The vehicle's data leave it out.
    pub exempt: bool,
    /// The player's mode holds the limiter back.
    pub blocked: bool,
}

impl Pedals {
    fn held(&self) -> bool {
        self.may
            && self.accelerate < PAST_THE_NOTCH
            && self.brake <= 0.0
            && !self.busy
            && !self.exempt
            && !self.blocked
    }

    /// Whether this frame is limited, and the time to keep: `since` is when a
    /// condition last failed (0: the wait is over), `now` the title's time.
    pub(super) fn step(&self, since: u32, now: u32) -> (bool, u32) {
        let resting = since != 0 && now.wrapping_sub(since) < WAIT_MS;
        match (self.held(), resting) {
            (true, false) => (true, 0),
            (true, true) => (false, since),
            (false, _) => (false, now),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELD: Pedals =
        Pedals { accelerate: 0.5, brake: 0.0, may: true, busy: false, exempt: false, blocked: false };

    #[test]
    fn every_condition_must_hold() {
        assert_eq!(HELD.step(0, 9000), (true, 0));
        for failed in [
            Pedals { accelerate: 0.88, ..HELD },
            Pedals { accelerate: f32::NAN, ..HELD },
            Pedals { brake: 0.01, ..HELD },
            Pedals { may: false, ..HELD },
            Pedals { busy: true, ..HELD },
            Pedals { exempt: true, ..HELD },
            Pedals { blocked: true, ..HELD },
        ] {
            assert_eq!(failed.step(0, 9000), (false, 9000), "{failed:?}");
        }
        assert!(Pedals { accelerate: 0.87, ..HELD }.step(0, 1).0);
        assert!(Pedals { accelerate: 0.0, ..HELD }.step(0, 1).0, "a trigger let go is below the notch too");
    }

    #[test]
    fn it_comes_back_after_the_wait_which_runs_on_untouched() {
        assert_eq!(HELD.step(5000, 6749), (false, 5000));
        assert_eq!(HELD.step(5000, 6750), (true, 0));
        assert_eq!(Pedals { brake: 1.0, ..HELD }.step(5000, 6000), (false, 6000), "it starts anew");
        let late = u32::MAX - 999;
        assert_eq!(HELD.step(late, 749), (false, late), "the title's time goes round");
        assert_eq!(HELD.step(late, 750), (true, 0));
    }
}
