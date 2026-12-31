//! Which HID pads are read beside those of XInput: one rule, for the game and
//! for the launcher.

use crate::settings::Mode;
use crate::xinput::origin::{self, Verdict};
use crate::{PADS, PadState};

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

/// The rule, what it last said to the log, and what the pads showed.
#[derive(Default)]
pub(crate) struct Beside {
    said: Option<Verdict>,
    shown: Shown,
    /// The PlayStation pads that are only looked at; kept for its capacity.
    looked: Vec<(u64, PadState)>,
}

impl Beside {
    /// `xinput`: what XInput reads now, by slot.
    pub(crate) fn wanted(&mut self, sony: Mode, others: bool, xinput: &[Option<PadState>; PADS]) -> Wanted {
        let slots = xinput.iter().flatten().count();
        wanted(sony, others, slots, || {
            let verdict = origin::verdict(slots);
            // A look lasts a moment; its end is what is worth a line.
            if verdict != Verdict::NotKnownYet && self.said.replace(verdict) != Some(verdict) {
                tracing::info!(slots, "pads: PlayStation pads are {}", verdict.words());
            }
            match verdict {
                Verdict::Apart => true,
                Verdict::NotKnownYet => false,
                _ => self.showed(xinput),
            }
        })
    }

    /// Whether the pads themselves showed that none of XInput's is a translation.
    fn showed(&mut self, xinput: &[Option<PadState>; PADS]) -> bool {
        self.shown.xinput(xinput);
        if self.shown.open() {
            self.looked.clear();
            crate::playstation::look_into(&mut self.looked);
            // Behind another window Steam hands nothing on, and nothing is shown.
            if self.shown.pressed(&self.looked, crate::xinput::origin::in_front) {
                tracing::info!("pads: PlayStation pads are read: one was pressed {PRESSES} times and no Xbox pad moved, so none is its translation");
            }
        }
        self.shown.apart
    }
}

/// So many presses of a PlayStation pad that no XInput pad follows show that
/// none is its translation: the first ones would long have come through.
const PRESSES: u32 = 3;

/// What the pads showed since XInput's slots last changed. A pad in XInput may
/// be nobody's: a virtual one that a program left there keeps a DualSense out for
/// ever by the look at the devices alone. A translation follows each press; one
/// that ever moves is taken for a translation until the slots change.
#[derive(Default)]
struct Shown {
    /// XInput's pads as they were first seen.
    first: [Option<PadState>; PADS],
    moved: bool,
    apart: bool,
    presses: u32,
    /// The buttons each PlayStation pad held at the last look.
    held: Vec<(u64, u32)>,
}

impl Shown {
    fn xinput(&mut self, pads: &[Option<PadState>; PADS]) {
        if pads.iter().zip(&self.first).any(|(now, first)| now.is_some() != first.is_some()) {
            *self = Shown { first: *pads, ..Shown::default() };
        }
        self.moved |= pads.iter().zip(&self.first).any(|(now, first)| matches!((now, first), (Some(now), Some(first)) if differs(now, first)));
    }

    /// Whether a press can still show something.
    fn open(&self) -> bool {
        !self.apart && !self.moved
    }

    /// Counts the new presses among `pads`; `true`: the last one that was missing.
    fn pressed(&mut self, pads: &[(u64, PadState)], in_front: impl Fn() -> bool) -> bool {
        let before = std::mem::take(&mut self.held);
        for (id, pad) in pads {
            let held = before.iter().find(|(of, _)| of == id).map(|(_, held)| *held);
            // A pad's first look has no press: what is held then was held before.
            if held.is_some_and(|held| pad.buttons & !held != 0) && in_front() {
                self.presses += 1;
            }
            self.held.push((*id, pad.buttons));
        }
        self.apart = self.presses >= PRESSES;
        self.apart
    }
}

/// More than a stick's own unrest.
fn differs(now: &PadState, first: &PadState) -> bool {
    let axes = |pad: &PadState| [pad.left_x, pad.left_y, pad.right_x, pad.right_y, pad.left_trigger, pad.right_trigger];
    now.buttons != first.buttons || axes(now).iter().zip(axes(first)).any(|(now, first)| (now - first).abs() > 0.15)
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

    fn pad(buttons: u32) -> PadState {
        PadState { buttons, ..Default::default() }
    }

    /// Presses and lets go `times` times; what XInput's one pad does meanwhile.
    fn press(shown: &mut Shown, times: u32, xinput: impl Fn(u32) -> PadState, in_front: bool) -> bool {
        for _ in 0..times {
            for buttons in [0, crate::A] {
                shown.xinput(&[Some(xinput(buttons)), None, None, None]);
                if shown.open() {
                    shown.pressed(&[(7, pad(buttons))], || in_front);
                }
            }
        }
        shown.apart
    }

    #[test]
    fn a_pad_of_xinput_that_never_moves_does_not_keep_a_playstation_pad_out() {
        let mut shown = Shown::default();
        assert!(!press(&mut shown, PRESSES - 1, |_| pad(0), true), "not yet");
        assert!(press(&mut shown, 1, |_| pad(0), true));
        // A second player's Xbox pad may move from then on.
        assert!(press(&mut shown, 1, pad, true));
        shown.xinput(&[Some(pad(0)), Some(pad(0)), None, None]);
        assert!(!shown.apart, "another pad in XInput has to show it anew");
    }

    #[test]
    fn a_translation_that_follows_keeps_it_out() {
        let mut shown = Shown::default();
        assert!(!press(&mut shown, 20, pad, true));
        assert!(!press(&mut shown, 20, |_| pad(0), true), "nor later, when it rests");
        // One that hands on the sticks alone moves too.
        let mut shown = Shown::default();
        shown.xinput(&[Some(pad(0)), None, None, None]);
        shown.xinput(&[Some(PadState { left_x: 0.5, ..pad(0) }), None, None, None]);
        assert!(!shown.open());
        assert!(!differs(&PadState { left_x: 0.05, ..pad(0) }, &pad(0)), "a stick's unrest is no move");
    }

    #[test]
    fn a_press_behind_another_window_or_before_the_first_look_shows_nothing() {
        assert!(!press(&mut Shown::default(), 20, |_| pad(0), false));
        let mut shown = Shown::default();
        shown.xinput(&[Some(pad(0)), None, None, None]);
        for _ in 0..20 {
            shown.pressed(&[(7, pad(crate::A))], || true);
        }
        assert_eq!(shown.presses, 0, "held since before");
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
