//! Which HID pads are read beside those of XInput: one rule, for the game and
//! for the launcher.

use crate::settings::Mode;
use crate::xinput::origin::{self, Verdict};

/// The HID pads to read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Wanted {
    pub sony: bool,
    pub others: bool,
}

/// The rule (pure). `others`: the player wants the other HID pads too;
/// `slots`: how many pads XInput reads now; `apart`: none of those can be a
/// PlayStation pad in another program's translation. Nothing proves that of
/// the other pads, so they stay out beside XInput.
fn wanted(sony: Mode, others: bool, slots: usize, apart: impl FnOnce() -> bool) -> Wanted {
    match sony {
        Mode::Both => Wanted { sony: true, others },
        Mode::Off => Wanted { sony: false, others: others && slots == 0 },
        Mode::Auto if slots == 0 => Wanted { sony: true, others },
        Mode::Auto => Wanted { sony: apart(), others: false },
    }
}

/// The rule, and what it last said to the log.
#[derive(Default)]
pub(crate) struct Beside(Option<Verdict>);

impl Beside {
    pub(crate) fn wanted(&mut self, sony: Mode, others: bool, slots: usize) -> Wanted {
        wanted(sony, others, slots, || {
            let verdict = origin::verdict(slots);
            // A look lasts a moment; its end is what is worth a line.
            if verdict != Verdict::NotKnownYet && self.0.replace(verdict) != Some(verdict) {
                tracing::info!(slots, "pads: PlayStation pads are {}", verdict.words());
            }
            verdict == Verdict::Apart
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTHING: Wanted = Wanted { sony: false, others: false };
    const ALL: Wanted = Wanted { sony: true, others: true };

    #[test]
    fn by_default_a_playstation_pad_is_read_unless_xinput_may_have_it() {
        assert_eq!(wanted(Mode::Auto, true, 0, || panic!("nothing to ask")), ALL);
        assert_eq!(wanted(Mode::Auto, true, 1, || true), Wanted { sony: true, others: false });
        assert_eq!(wanted(Mode::Auto, true, 1, || false), NOTHING);
    }

    #[test]
    fn always_and_off_ask_nothing() {
        for slots in [0, 1, 4] {
            assert_eq!(wanted(Mode::Both, true, slots, || panic!("asked")), ALL);
            assert_eq!(wanted(Mode::Both, false, slots, || panic!("asked")), Wanted { sony: true, others: false });
        }
        assert_eq!(wanted(Mode::Off, true, 0, || panic!("asked")), Wanted { sony: false, others: true });
        assert_eq!(wanted(Mode::Off, true, 1, || panic!("asked")), NOTHING);
        assert_eq!(wanted(Mode::Off, false, 0, || panic!("asked")), NOTHING);
    }
}
