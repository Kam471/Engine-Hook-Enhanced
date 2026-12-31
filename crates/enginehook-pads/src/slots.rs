//! The four slots: which pad sits in which, reading them all, and writing
//! to the pad of a slot through whatever reads it.

#[cfg(windows)]
use crate::battery::Battery;
#[cfg(any(windows, test))]
use crate::motors::Motors;
#[cfg(windows)]
use crate::orders::Orders;
#[cfg(any(windows, test))]
use crate::trigger::Side;
#[cfg(windows)]
use crate::Can;
#[cfg(windows)]
use crate::beside::Beside;
#[cfg(windows)]
use crate::settings::{self, Mode};
use crate::{PADS, PadState};
#[cfg(windows)]
use crate::{generic, playstation, stadia, xinput};

/// The pads of the PC in four slots. XInput keeps its own slot numbers; the
/// other pads take the free ones and keep theirs while they stay.
#[cfg(windows)]
#[derive(Default)]
pub struct Pads {
    xinput: xinput::Slots,
    beside: Beside,
    pads: [Option<PadState>; PADS],
    hid_slots: [Option<u64>; PADS],
    /// The HID pads' states, refilled every read; kept for its capacity.
    hid: Vec<(u64, PadState)>,
    /// The orders each slot's pad last got, and which pad that was.
    carried: [(Option<u64>, Orders); PADS],
    /// The slots XInput answered at the last read.
    xinput_there: [bool; PADS],
    /// The motors last asked of each slot's pad.
    asked: [Motors; PADS],
    /// How hard each slot's trigger motors shake by order, left and right.
    shake: [[u16; 2]; PADS],
    /// The one slot whose trigger motors tell of the vehicle, how hard they do
    /// now, and when they were last told ([`crate::impulse`]).
    driver: Option<usize>,
    felt: [u16; 2],
    felt_at: Option<std::time::Instant>,
}

#[cfg(windows)]
impl Pads {
    /// Reads every pad into its slot. `sony_only`: XInput is left alone.
    pub fn read(&mut self, sony_only: bool) -> &[Option<PadState>; PADS] {
        let xinput = if sony_only { [None; PADS] } else { std::array::from_fn(|slot| self.xinput.read(slot)) };
        let sony = if sony_only {
            Mode::Both
        } else {
            settings::sony()
        };
        self.xinput_there = xinput.map(|pad| pad.is_some());
        let there = xinput.iter().flatten().count();
        let wanted = self.beside.wanted(sony, settings::generic(), there);
        self.hid.clear();
        if wanted.sony {
            playstation::pads_into(&mut self.hid);
        }
        if wanted.others {
            generic::pads_into(&mut self.hid);
        }
        self.pads = slots(xinput, &mut self.hid_slots, &self.hid);
        if let Some(stadia) = stadia::latest()
            && let Some(free) = self.pads.iter_mut().find(|p| p.is_none())
        {
            *free = Some(stadia);
        }
        let mut with_motors = (0..PADS).filter(|&slot| self.pads[slot].is_some() && self.can(slot).trigger_motors);
        let one = with_motors.next().filter(|_| with_motors.next().is_none() && crate::impulse::enabled());
        if std::mem::replace(&mut self.driver, one) != one {
            self.felt = [0; 2];
        }
        crate::impulse::pad(one.and_then(|slot| self.pads[slot]).map(|pad| (pad.left_trigger, pad.right_trigger)));
        &self.pads
    }

    /// The pad of `slot` as last read.
    pub fn pad(&self, slot: usize) -> Option<PadState> {
        self.pads[slot]
    }

    /// What the pad in `slot` can do, as far as the last read knows it.
    pub fn can(&self, slot: usize) -> Can {
        match self.hid_slots[slot] {
            Some(id) if id & generic::ID == 0 => playstation::can(id),
            Some(_) => Can::default(),
            None => Can {
                trigger_motors: self.xinput_there[slot] && !self.xinput.through_shim(slot) && settings::motors().triggers,
                ..Can::default()
            },
        }
    }

    /// Whether a PlayStation pad that we read ourselves sits in `slot`.
    pub fn playstation(&self, slot: usize) -> bool {
        self.hid_slots[slot].is_some_and(|id| id & generic::ID == 0)
    }

    /// Whether the pad in `slot` is one of XInput's: an Xbox pad, or what another
    /// program makes of one.
    pub fn xinput(&self, slot: usize) -> bool {
        self.xinput_there[slot] && self.hid_slots[slot].is_none()
    }

    /// Whether the buttons of the player's pad in `slot` bear PlayStation's shapes: a
    /// pad of that kind, or an XInput one while such a pad is on the PC that nobody
    /// here reads: Steam or DS4Windows hand it on as an Xbox pad.
    pub fn shapes(&self, slot: usize) -> bool {
        let handed_on = || self.xinput(slot) && !(0..PADS).any(|slot| self.playstation(slot)) && playstation::attached();
        self.can(slot).shapes || handed_on()
    }

    /// Sets the motors of the pad in `slot`; `xinput`: an XInput pad may be
    /// written to.
    pub fn motors(&mut self, slot: usize, motors: Motors, xinput: bool) {
        self.asked[slot] = motors;
        if let Some(id) = self.hid_slots[slot] {
            if id & generic::ID == 0 {
                playstation::rumble(id, motors);
            }
            return;
        }
        if !xinput {
            return;
        }
        let slots = (0..PADS).filter(|&s| self.pads[s].is_some() && self.hid_slots[s].is_none()).count();
        let motors = shaken(motors, self.shake[slot]);
        let motors = if self.driver == Some(slot) { shaken(motors, self.felt) } else { motors };
        // Turned off, nothing wants a trigger motor, and the pad stays XInput's.
        let motors = if crate::impulse::asked_for() { motors } else { Motors { left: 0, right: 0, ..motors } };
        self.xinput.write(slot, motors, self.pads[slot].as_ref(), slots);
    }

    /// Hands the pad in `slot` its orders. Asked at every poll: nothing is
    /// done while the orders and the pad are those of the last time. A pad
    /// does what it can of them: a light, trigger effects, or, with trigger
    /// motors alone, the shaking of a vibration (`xinput`: an XInput pad may
    /// be written to).
    pub fn carry(&mut self, slot: usize, orders: Orders, xinput: bool) {
        self.feel(slot, xinput);
        let seat = self.hid_slots[slot];
        if std::mem::replace(&mut self.carried[slot], (seat, orders)) == (seat, orders) {
            return;
        }
        let can = self.can(slot);
        if let Some(id) = seat.filter(|_| can.light || can.trigger_effects) {
            playstation::order(id, orders);
        }
        let shake = if can.trigger_motors { orders.triggers.map(|trigger| crate::impulse::softened(trigger.shake())) } else { [0; 2] };
        if std::mem::replace(&mut self.shake[slot], shake) != shake && xinput {
            self.motors(slot, self.asked[slot], xinput);
        }
    }

    /// Brings the vehicle's feedback to the trigger motors of its one pad.
    fn feel(&mut self, slot: usize, xinput: bool) {
        if self.driver != Some(slot) || !xinput {
            return;
        }
        let levels = crate::impulse::levels();
        let early = self.felt_at.is_some_and(|at| at.elapsed().as_millis() < u128::from(crate::impulse::EVERY_MS));
        if early || !crate::impulse::differs(self.felt, levels) {
            return;
        }
        (self.felt, self.felt_at) = (levels, Some(std::time::Instant::now()));
        self.motors(slot, self.asked[slot], xinput);
    }

    /// The battery of the pad in `slot`, where the pad says one; `xinput`:
    /// an XInput pad may be asked.
    pub fn battery(&self, slot: usize, xinput: bool) -> Option<Battery> {
        if let Some(id) = self.hid_slots[slot] {
            return if id & generic::ID == 0 { playstation::battery(id) } else { None };
        }
        if self.xinput.through_shim(slot) || !xinput {
            return None;
        }
        xinput::battery::xinput(slot)
    }
}

/// `motors` with each trigger motor at least as hard as its order `shake`s it.
#[cfg(any(windows, test))]
fn shaken(motors: Motors, shake: [u16; 2]) -> Motors {
    Motors {
        left: motors.left.max(shake[Side::Left as usize]),
        right: motors.right.max(shake[Side::Right as usize]),
        ..motors
    }
}

/// Stops every pad's motors, on whichever API wrote them, and frees the
/// triggers an effect holds; `xinput`: the motors of XInput too. `true`: a pad was told by a report that is still on its way.
#[cfg(windows)]
pub fn stop_motors(xinput: bool) -> bool {
    xinput::stop(xinput);
    playstation::stop()
}

/// Prints the pads there are, then what the generic ones send for `seconds`.
#[cfg(windows)]
pub fn monitor(seconds: u64) {
    let xinput: Vec<String> =
        (0..PADS).filter(|&slot| xinput::now(slot).is_some()).map(|slot| slot.to_string()).collect();
    if xinput.is_empty() {
        println!("XInput pads: none.");
    } else {
        println!("XInput pads (read first) in slots {}.", xinput.join(", "));
        match settings::sony() {
            Mode::Off => println!("PlayStation pads: off (ENGINEHOOK_DUALSENSE=0)."),
            Mode::Both => println!("PlayStation pads: always read (ENGINEHOOK_DUALSENSE=1)."),
            Mode::Auto => println!("PlayStation pads: {}.", xinput::origin::verdict_now(xinput.len()).words()),
        }
    }
    if !settings::generic() {
        println!("Generic HID pads: off (ENGINEHOOK_GENERIC_PADS=0).");
        return;
    }
    generic::monitor(seconds);
}

/// The HID `pads` in the slots XInput leaves free, each where it was.
fn slots(
    mut xinput: [Option<PadState>; PADS],
    assigned: &mut [Option<u64>; PADS],
    pads: &[(u64, PadState)],
) -> [Option<PadState>; PADS] {
    for (slot, owner) in xinput.iter_mut().zip(assigned.iter_mut()) {
        if slot.is_none()
            && let Some((_, state)) = pads.iter().find(|(id, _)| Some(*id) == *owner)
        {
            *slot = Some(*state);
        } else {
            *owner = None;
        }
    }
    for &(id, state) in pads {
        if assigned.contains(&Some(id)) {
            continue;
        }
        let Some(slot) = xinput.iter().position(Option::is_none) else {
            break;
        };
        xinput[slot] = Some(state);
        assigned[slot] = Some(id);
    }
    xinput
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{A, B, X, Y};

    #[test]
    fn hid_pads_come_and_go_beside_xinput() {
        let physical = PadState { buttons: A, ..PadState::default() };
        let xbox = PadState { buttons: Y, ..PadState::default() };
        let mut assigned = [None; PADS];
        let none = [None; PADS];
        assert_eq!(slots(none, &mut assigned, &[(1, physical)])[0], Some(physical));
        let xinput = [None, None, Some(xbox), None];
        assert_eq!(slots(xinput, &mut assigned, &[]), xinput, "not wanted beside it");
        assert_eq!(assigned, none.map(|_: Option<PadState>| None));
        assert_eq!(slots(xinput, &mut assigned, &[(1, physical)]), [Some(physical), None, Some(xbox), None]);
        // An Xbox pad that comes takes its own slot: the other moves.
        let taken = [Some(xbox), None, None, None];
        assert_eq!(slots(taken, &mut assigned, &[(1, physical)]), [Some(xbox), Some(physical), None, None]);
    }

    #[test]
    fn a_vibration_order_shakes_a_trigger_motor_no_less_than_asked() {
        let asked = Motors { low: 7, high: 8, left: 100, right: 0 };
        assert_eq!(shaken(asked, [0, 0]), asked);
        assert_eq!(shaken(asked, [50, 900]), Motors { left: 100, right: 900, ..asked });
    }

    #[test]
    fn a_surviving_hid_pad_keeps_its_slot_through_disconnect_and_reconnect() {
        let a = PadState {
            buttons: A,
            ..PadState::default()
        };
        let b = PadState {
            buttons: B,
            ..PadState::default()
        };
        let x = PadState {
            buttons: X,
            ..PadState::default()
        };
        let xinput = [None, Some(x), None, None];
        let mut assigned = [None; PADS];
        assert_eq!(
            slots(xinput, &mut assigned, &[(7, a), (8, b)]),
            [Some(a), Some(x), Some(b), None]
        );
        assert_eq!(
            slots(xinput, &mut assigned, &[(8, b)]),
            [None, Some(x), Some(b), None]
        );
        assert_eq!(
            slots(xinput, &mut assigned, &[(8, b), (9, a)]),
            [Some(a), Some(x), Some(b), None]
        );
    }
}
