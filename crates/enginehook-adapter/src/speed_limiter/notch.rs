//! When the right trigger has its notch in a vehicle, as the title's PS5
//! build decides it. Plain values in, no title memory.

/// The vehicle's facts the title asks before the trigger's.
#[derive(Clone, Copy, Debug)]
pub(super) struct Vehicle {
    /// The class of the vehicle.
    pub class: u8,
    /// The driving record lets effects be; a vehicle without one is let.
    pub may: bool,
    /// It has gears, and one is in.
    pub geared: bool,
}

/// The class that never has a notch.
const NEVER: u8 = 8;
/// Those that have it whatever the trigger does.
const ALWAYS: std::ops::RangeInclusive<u8> = 9..=11;
/// How far the trigger may move and count as held still.
const STILL: f32 = 0.1;
/// No pull is remembered.
pub(super) const NONE: f32 = -1.0;

/// Whether the notch is there this frame. `last` is the pull remembered from
/// the last frame with a gear in; `pull` reads the trigger, -1 to 1, and is
/// asked only where it counts.
pub(super) fn due(vehicle: Vehicle, last: &mut f32, pull: impl FnOnce() -> f32) -> bool {
    if !vehicle.may || vehicle.class == NEVER {
        return false;
    }
    if ALWAYS.contains(&vehicle.class) {
        return true;
    }
    let pull = pull();
    if vehicle.geared {
        *last = pull;
        return true;
    }
    // Between two gears it stays, unless the trigger moves.
    let still = *last + STILL > pull && pull > *last - STILL;
    if !still {
        *last = NONE;
    }
    still
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAR: Vehicle = Vehicle { class: 0, may: true, geared: true };

    #[test]
    fn a_class_never_always_or_by_its_gears() {
        let mut last = NONE;
        let unread = || panic!("the trigger does not count here");
        assert!(!due(Vehicle { class: 8, ..CAR }, &mut last, unread));
        for class in 9..=11 {
            assert!(due(Vehicle { class, geared: false, ..CAR }, &mut last, unread));
            assert!(!due(Vehicle { class, may: false, ..CAR }, &mut last, unread));
        }
        assert_eq!(last, NONE);
        assert!(due(CAR, &mut last, || 0.4));
        assert!(due(Vehicle { class: 12, ..CAR }, &mut last, || 0.6));
        assert_eq!(last, 0.6);
    }

    #[test]
    fn between_gears_it_stays_while_the_trigger_is_still() {
        let shifting = Vehicle { geared: false, ..CAR };
        let mut last = NONE;
        assert!(!due(shifting, &mut last, || 0.0), "nothing to compare with yet");
        assert!(due(CAR, &mut last, || 0.5));
        assert!(due(shifting, &mut last, || 0.59));
        assert!(due(shifting, &mut last, || 0.41), "compared with the pull in gear, not the last one");
        assert_eq!(last, 0.5);
        assert!(!due(shifting, &mut last, || 0.61));
        assert!(!due(shifting, &mut last, || 0.5), "gone until a gear is in");
        assert!(due(CAR, &mut last, || 0.5));
        assert!(!due(shifting, &mut last, || 0.39));
    }
}
