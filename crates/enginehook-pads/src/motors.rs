//! The four rumble motors the title sets on a pad: the two in the grips and
//! the two in the triggers.

/// One request of the title, each motor from 0 to `u16::MAX`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Motors {
    /// The heavy motor in the left grip.
    pub low: u16,
    /// The light motor in the right grip.
    pub high: u16,
    /// The motor in the left trigger.
    pub left: u16,
    /// The motor in the right trigger.
    pub right: u16,
}

/// Which motors the player lets run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allowed {
    pub grips: bool,
    pub triggers: bool,
}

impl Motors {
    pub const OFF: Motors = Motors { low: 0, high: 0, left: 0, right: 0 };

    /// The title's four levels (0.0 to 1.0) in its order: low, high, left
    /// trigger, right trigger. A motor that is not `allowed` stays still.
    pub fn of(levels: [f32; 4], allowed: Allowed) -> Motors {
        let speed = |level: f32| (level.clamp(0.0, 1.0) * f32::from(u16::MAX)) as u16;
        let [low, high, left, right] = levels.map(speed);
        let (low, high) = if allowed.grips { (low, high) } else { (0, 0) };
        let (left, right) = if allowed.triggers { (left, right) } else { (0, 0) };
        Motors { low, high, left, right }
    }

    /// The grip motors alone.
    pub fn grips(self) -> Motors {
        Motors { left: 0, right: 0, ..self }
    }

    /// The motors with the grip and trigger gains applied (`0` to `2`, `1`
    /// leaves a motor as it was); rounding keeps every non-zero level alive.
    pub fn scaled(self, grip: f32, trigger: f32) -> Motors {
        Motors {
            low: scale(self.low, grip),
            high: scale(self.high, grip),
            left: scale(self.left, trigger),
            right: scale(self.right, trigger),
        }
    }

    pub fn packed(self) -> u64 {
        u64::from(self.low) | u64::from(self.high) << 16 | u64::from(self.left) << 32 | u64::from(self.right) << 48
    }

    pub fn unpacked(packed: u64) -> Motors {
        Motors { low: packed as u16, high: (packed >> 16) as u16, left: (packed >> 32) as u16, right: (packed >> 48) as u16 }
    }

    pub fn triggers(self) -> bool {
        self.left != 0 || self.right != 0
    }
}

fn scale(motor: u16, gain: f32) -> u16 {
    let gain = if gain.is_finite() { gain.clamp(0.0, 2.0) } else { 1.0 };
    (f32::from(motor) * gain).round().clamp(0.0, f32::from(u16::MAX)) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Allowed = Allowed { grips: true, triggers: true };

    #[test]
    fn the_titles_four_levels_keep_their_motor() {
        let motors = Motors::of([1.0, 0.5, 0.25, 2.0], ALL);
        assert_eq!(motors, Motors { low: u16::MAX, high: 32767, left: 16383, right: u16::MAX });
        assert_eq!(Motors::unpacked(motors.packed()), motors);
        assert_eq!(Motors::of([f32::NAN, -1.0, 0.0, 0.0], ALL), Motors::OFF);
        assert!(motors.triggers() && !Motors { low: 9, high: 9, ..Motors::OFF }.triggers());
    }

    #[test]
    fn the_trigger_motors_can_be_turned_off() {
        let grips = Motors { low: u16::MAX, high: u16::MAX, left: 0, right: 0 };
        assert_eq!(Motors::of([1.0; 4], Allowed { triggers: false, ..ALL }), grips);
        assert_eq!(Motors::of([1.0; 4], ALL).grips(), grips);
        assert_eq!(Motors::of([1.0; 4], Allowed { grips: false, triggers: false }), Motors::OFF);
    }

    #[test]
    fn gains_scale_grips_and_triggers_apart_without_breaking_full_scale() {
        let motors = Motors { low: 1000, high: 1000, left: 1000, right: 1000 };
        assert_eq!(motors.scaled(1.0, 1.0), motors);
        assert_eq!(motors.scaled(0.5, 0.0), Motors { low: 500, high: 500, left: 0, right: 0 });
        assert_eq!(motors.scaled(2.0, 2.0), Motors { low: 2000, high: 2000, left: 2000, right: 2000 });
        assert_eq!(
            Motors { low: u16::MAX, high: 1, left: u16::MAX, right: 1 }.scaled(2.0, 2.0),
            Motors { low: u16::MAX, high: 2, left: u16::MAX, right: 2 }
        );
        assert_eq!(Motors { low: 7, high: 0, left: 7, right: 0 }.scaled(0.1, 0.1), Motors { low: 1, high: 0, left: 1, right: 0 });
        assert_eq!(motors.scaled(f32::NAN, f32::INFINITY), motors);
    }
}
