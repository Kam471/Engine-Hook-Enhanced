//! What is written to a PlayStation pad: its output report over USB and over
//! Bluetooth. The layouts are the pads' own, as the Linux driver
//! (`drivers/hid/hid-playstation.c`) and SDL (`SDL_hidapi_ps5.c`) name them:
//! one block of settings, the same on both links, after a head that differs,
//! and over Bluetooth a CRC-32 at the end.

use crate::motors::Motors;
use crate::trigger::{Side, Trigger};
use super::Sony;
use super::trigger::{encode, motor};

/// What the pad is to do now. Two of these that are equal need no report.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Out {
    pub motors: Motors,
    /// The light bar's red, green and blue; `None`: the pad's own light stays.
    pub light: Option<[u8; 3]>,
    /// The effect of each trigger, by [`Side`]; one that is off leaves the
    /// trigger to its motor level in `motors`.
    pub triggers: [Trigger; 2],
    /// The title's haptics are playing on the pad's audio endpoint, which
    /// takes over the grip actuators: send no rumble-emulation bits.
    pub haptics: bool,
    /// A DualSense on Bluetooth plays sound: through its own speaker, or back
    /// through its jack. `None`: nothing is said of it.
    pub speaker: Option<bool>,
}

/// The light a pad shows: the title's colour over the player's own, unless
/// the player wants no light written (`own` is `None`) or not the title's.
pub(super) fn shown(own: Option<[u8; 3]>, title: Option<[u8; 3]>, title_on: bool) -> Option<[u8; 3]> {
    own.map(|own| title.filter(|_| title_on).unwrap_or(own))
}

/// The least time between two reports that only change the light: 30 a
/// second. A light the title pulses changes at every one of its updates;
/// the pad's reader does not read while a report goes out.
pub(super) const LIGHT_EVERY: std::time::Duration = std::time::Duration::from_millis(33);

/// Whether a report goes out now, `sent` being what the pad does and
/// `wanted` what it is to do. A light alone waits for its turn, and the
/// newest colour goes then; motors never wait, and take the newest colour
/// along. `since_light`: how long ago a report last changed the light.
pub(super) fn due(sent: &Out, wanted: &Out, since_light: Option<std::time::Duration>) -> bool {
    if wanted == sent {
        return false;
    }
    wanted.light == sent.light
        || Out { light: sent.light, ..*wanted } != *sent
        || since_light.is_none_or(|since| since >= LIGHT_EVERY)
}

pub(super) fn crc32(parts: &[&[u8]]) -> u32 {
    let mut crc = !0u32;
    for byte in parts.iter().flat_map(|p| p.iter()) {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}

/// A Bluetooth output report: the length the pad takes, CRC in bytes 74..78.
const BLUETOOTH: usize = 78;

/// The DualSense's flags: which parts of the block the pad is to take.
mod dualsense {
    /// The two grip motors, as plain rumble.
    pub const RUMBLE: u8 = 0x03;
    pub const RIGHT_TRIGGER: u8 = 0x04;
    pub const LEFT_TRIGGER: u8 = 0x08;
    /// Where the block has the grip motors (right, then left) and the 11
    /// bytes of each trigger's effect.
    pub const MOTORS: usize = 2;
    pub const RIGHT_EFFECT: usize = 10;
    pub const LEFT_EFFECT: usize = 21;
    /// The second flags, and in them: the light bar is set.
    pub const FLAGS_1: usize = 1;
    pub const LIGHT_BAR: u8 = 0x04;
    /// The third flags, and in them: the light's start is set. The start
    /// "fade out" ends the blue glow a pad shows by itself on Bluetooth,
    /// which would lie over the colour; the Linux driver sends it once too.
    pub const FLAGS_2: usize = 38;
    pub const LIGHT_START: u8 = 0x02;
    pub const START: usize = 41;
    pub const FADE_OUT: u8 = 0x02;
    pub const COLOUR: usize = 44;
    /// The sound: that its path is set (first flags), the speaker's loudness
    /// and its preamplifier, and where the block has them.
    pub const SOUND_PATH: u8 = 0x80;
    pub const SPEAKER_LOUDNESS: u8 = 0x20;
    pub const LOUDNESS: usize = 5;
    pub const PATH: usize = 7;
    pub const TO_SPEAKER: u8 = 3 << 4;
    /// In the second flags.
    pub const PREAMP_SET: u8 = 0x80;
    pub const PREAMP: usize = 37;
    /// The least the block is long: up to the light's blue.
    pub const BLOCK: usize = 47;
}

/// The DualShock 4's block: the flag for its light, and where the colour is.
mod dualshock4 {
    pub const LIGHT_BAR: u8 = 0x02;
    pub const COLOUR: usize = 5;
}

/// The output report that makes `pad` do `out`. `length` is what the pad's
/// descriptor says a report is long; `first`: no report went to this pad yet.
/// The DualShock 4 has no trigger motors: its grip motors do what they did,
/// and the trigger levels and effects go nowhere.
pub(super) fn report(pad: Sony, bluetooth: bool, length: usize, out: &Out, first: bool) -> Vec<u8> {
    let Motors { low, high, left, right } = out.motors;
    let (low, high) = ((low >> 8) as u8, (high >> 8) as u8);
    let least = match pad {
        Sony::DualSense => 1 + dualsense::BLOCK,
        Sony::DualShock4 => 32,
    };
    let mut r = vec![0u8; if bluetooth { BLUETOOTH } else { length.max(least) }];
    let block = match (pad, bluetooth) {
        (Sony::DualSense, false) => {
            r[0] = 0x02;
            1
        }
        (Sony::DualSense, true) => {
            r[0] = 0x31;
            r[1] = 0x00;
            r[2] = 0x10;
            3
        }
        (Sony::DualShock4, false) => {
            r[0] = 0x05;
            1
        }
        (Sony::DualShock4, true) => {
            r[0] = 0x11;
            r[1] = 0xC0;
            3
        }
    };
    match pad {
        Sony::DualSense => {
            let b = &mut r[block..];
            // With the haptics player driving the actuators, the title's grip
            // motors are mixed into its haptic stream as a hum instead. Leave
            // the rumble-emulation bits and bytes clear; trigger effects and
            // the light bar still go out normally. An off trigger in this mode
            // sends a zeroed effect and no flag, so it cannot start a trigger
            // motor alongside the audio.
            let mut flags = if out.haptics { 0 } else { dualsense::RUMBLE };
            if !out.haptics {
                b[dualsense::MOTORS] = high;
                b[dualsense::MOTORS + 1] = low;
            }
            let effect = |side: Side, level| -> Option<[u8; 11]> {
                match (out.triggers[side as usize], out.haptics) {
                    (Trigger::Off, true) => None,
                    (Trigger::Off, false) => Some(encode(motor(level))),
                    (effect, _) => Some(encode(effect)),
                }
            };
            if let Some(bytes) = effect(Side::Right, right) {
                flags |= dualsense::RIGHT_TRIGGER;
                b[dualsense::RIGHT_EFFECT..][..11].copy_from_slice(&bytes);
            }
            if let Some(bytes) = effect(Side::Left, left) {
                flags |= dualsense::LEFT_TRIGGER;
                b[dualsense::LEFT_EFFECT..][..11].copy_from_slice(&bytes);
            }
            if let Some(speaker) = out.speaker.filter(|_| bluetooth) {
                flags |= dualsense::SOUND_PATH;
                if speaker {
                    flags |= dualsense::SPEAKER_LOUDNESS;
                    b[dualsense::LOUDNESS] = 0x64;
                    b[dualsense::PATH] = dualsense::TO_SPEAKER;
                    b[dualsense::FLAGS_1] |= dualsense::PREAMP_SET;
                    b[dualsense::PREAMP] = 0x02;
                }
            }
            b[0] = flags;
            if let Some(colour) = out.light {
                b[dualsense::FLAGS_1] |= dualsense::LIGHT_BAR;
                b[dualsense::COLOUR..][..3].copy_from_slice(&colour);
                if first {
                    b[dualsense::FLAGS_2] = dualsense::LIGHT_START;
                    b[dualsense::START] = dualsense::FADE_OUT;
                }
            }
        }
        Sony::DualShock4 => {
            let b = &mut r[block..];
            b[0] = 0x01;
            b[3] = high;
            b[4] = low;
            if let Some(colour) = out.light {
                b[0] |= dualshock4::LIGHT_BAR;
                b[dualshock4::COLOUR..][..3].copy_from_slice(&colour);
            }
        }
    }
    if bluetooth {
        let crc = crc32(&[&[0xA2], &r[..BLUETOOTH - 4]]);
        r[BLUETOOTH - 4..].copy_from_slice(&crc.to_le_bytes());
        r.resize(length.max(BLUETOOTH), 0);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grips(low: u16, high: u16) -> Out {
        Out { motors: Motors { low, high, ..Motors::OFF }, ..Out::default() }
    }

    #[test]
    fn the_crc_is_ieee_crc_32() {
        assert_eq!(crc32(&[b"1234", b"56789"]), 0xCBF4_3926);
    }

    #[test]
    fn reports_put_the_grip_motors_where_the_pads_read_them() {
        let r = report(Sony::DualSense, false, 48, &grips(0xFF00, 0x8000), false);
        assert_eq!(r.len(), 48);
        assert_eq!(&r[..5], &[0x02, 0x0F, 0x00, 0x80, 0xFF]);
        let r = report(Sony::DualShock4, false, 32, &grips(0x1000, 0x2000), false);
        assert_eq!(r.len(), 32);
        assert_eq!(&r[..6], &[0x05, 0x01, 0x00, 0x00, 0x20, 0x10]);
        for pad in [Sony::DualSense, Sony::DualShock4] {
            for length in [78, 547] {
                let r = report(pad, true, length, &grips(0xFFFF, 0), false);
                assert_eq!(r.len(), length);
                let crc = crc32(&[&[0xA2], &r[..74]]);
                assert_eq!(&r[74..78], &crc.to_le_bytes());
                assert!(r[78..].iter().all(|&b| b == 0));
            }
        }
        let r = report(Sony::DualSense, true, 547, &grips(0xFFFF, 0), false);
        assert_eq!(&r[..7], &[0x31, 0x00, 0x10, 0x0F, 0x00, 0x00, 0xFF]);
        let r = report(Sony::DualShock4, true, 547, &grips(0xFFFF, 0), false);
        assert_eq!(&r[..8], &[0x11, 0xC0, 0x00, 0x01, 0x00, 0x00, 0x00, 0xFF]);
    }

    #[test]
    fn the_speaker_is_opened_and_given_back_over_bluetooth_alone() {
        let out = |speaker| Out { haptics: true, speaker, light: Some([1, 2, 3]), ..Out::default() };
        let r = report(Sony::DualSense, true, 78, &out(Some(true)), false);
        assert_eq!((r[3], r[4], r[3 + 5], r[3 + 7], r[3 + 37]), (0xA0, 0x84, 0x64, 0x30, 0x02));
        assert_eq!(&r[74..78], &crc32(&[&[0xA2], &r[..74]]).to_le_bytes());
        let r = report(Sony::DualSense, true, 78, &out(Some(false)), false);
        assert_eq!((r[3], r[4], r[3 + 7]), (0x80, 0x04, 0x00), "back to the jack");
        let r = report(Sony::DualSense, true, 78, &out(None), false);
        assert_eq!((r[3], r[4]), (0x00, 0x04));
        let r = report(Sony::DualSense, false, 48, &out(Some(true)), false);
        assert_eq!((r[1], r[2]), (0x00, 0x04), "the cable has an audio device of its own");
    }

    #[test]
    fn the_triggers_effects_lie_right_then_left_and_stop_with_the_motors() {
        let out = Out { motors: Motors { low: 0, high: 0, left: u16::MAX, right: 0x2000 }, ..Out::default() };
        for (bluetooth, block) in [(false, 1), (true, 3)] {
            let r = report(Sony::DualSense, bluetooth, 78, &out, false);
            assert_eq!(r[block + 10..][..11], encode(motor(0x2000)), "right");
            assert_eq!(r[block + 21..][..11], encode(motor(u16::MAX)), "left");
            let still = report(Sony::DualSense, bluetooth, 78, &Out::default(), false);
            assert_eq!((still[block + 10], still[block + 21]), (0x05, 0x05), "a report that stops the grips stops the triggers");
            assert_eq!(still[block] & 0x0C, 0x0C, "and the pad is told to take them");
        }
        // No trigger motors there: the report is the one of the grips alone.
        assert_eq!(report(Sony::DualShock4, false, 32, &out, false), report(Sony::DualShock4, false, 32, &Out::default(), false));
    }

    #[test]
    fn an_ordered_effect_goes_before_the_triggers_motor_level_and_never_waits() {
        let weapon = Trigger::Weapon { start: 2, end: 6, strength: 8 };
        let out = Out { motors: Motors { left: u16::MAX, right: u16::MAX, ..Motors::OFF }, triggers: [Trigger::Off, weapon], ..Out::default() };
        for (bluetooth, block) in [(false, 1), (true, 3)] {
            let r = report(Sony::DualSense, bluetooth, 78, &out, false);
            assert_eq!(r[block + 10..][..11], encode(weapon), "right: the effect");
            assert_eq!(r[block + 21..][..11], encode(motor(u16::MAX)), "left: its motor level");
        }
        let lit = Out { light: Some([1, 2, 3]), ..Out::default() };
        let pulled = Out { light: Some([3, 2, 1]), triggers: [weapon, Trigger::Off], ..Out::default() };
        assert!(due(&lit, &pulled, Some(std::time::Duration::ZERO)));
        assert_eq!(report(Sony::DualShock4, false, 32, &Out { triggers: [weapon; 2], ..Out::default() }, false), report(Sony::DualShock4, false, 32, &Out::default(), false));
    }

    #[test]
    fn the_titles_colour_lies_over_the_players_own_where_the_player_lets_it() {
        let (own, title) = (Some([0, 0, 0x80]), Some([0xFF, 0, 0]));
        assert_eq!(shown(own, title, true), title);
        assert_eq!(shown(own, None, true), own, "the title gave the light back");
        assert_eq!(shown(own, title, false), own, "the title's lights are off");
        assert_eq!(shown(None, title, true), None, "the light bar is never touched");
    }

    #[test]
    fn a_light_alone_waits_its_turn_and_motors_never_wait() {
        use std::time::Duration;
        let light = |colour| Out { light: Some(colour), ..Out::default() };
        let (red, blue) = (light([0xFF, 0, 0]), light([0, 0, 0xFF]));
        assert!(!due(&red, &red, None), "nothing changed");
        assert!(due(&red, &blue, None), "the first light");
        assert!(!due(&red, &blue, Some(Duration::from_millis(5))));
        assert!(!due(&red, &blue, Some(LIGHT_EVERY - Duration::from_millis(1))));
        assert!(due(&red, &blue, Some(LIGHT_EVERY)));
        let shaking = Out { motors: Motors { low: 9, ..Motors::OFF }, ..blue };
        assert!(due(&red, &shaking, Some(Duration::ZERO)), "a motor takes the newest colour along");
        assert!(due(&red, &Out { motors: shaking.motors, ..red }, Some(Duration::ZERO)));
    }

    #[test]
    fn the_light_bar_lies_where_each_pad_reads_it() {
        let out = Out { light: Some([0x11, 0x22, 0x33]), ..Out::default() };
        for (bluetooth, block) in [(false, 1), (true, 3)] {
            let r = report(Sony::DualSense, bluetooth, 78, &out, true);
            assert_eq!((r[block + 1], &r[block + 44..block + 47]), (0x04, &[0x11, 0x22, 0x33][..]));
            assert_eq!((r[block + 38], r[block + 41]), (0x02, 0x02), "the pad's own glow ends once");
            let later = report(Sony::DualSense, bluetooth, 78, &out, false);
            assert_eq!((later[block + 38], later[block + 41]), (0, 0));
            assert_eq!(&later[block + 44..block + 47], &[0x11, 0x22, 0x33]);
            let r = report(Sony::DualShock4, bluetooth, 78, &out, true);
            assert_eq!((r[block], &r[block + 5..block + 8]), (0x03, &[0x11, 0x22, 0x33][..]));
        }
        // No light chosen: the pad is not told about its light at all.
        let plain = report(Sony::DualSense, false, 48, &Out::default(), true);
        assert_eq!((plain[2], plain[39], plain[42], &plain[45..48]), (0, 0, 0, &[0, 0, 0][..]));
        assert_eq!(report(Sony::DualShock4, false, 32, &Out::default(), true)[1], 0x01);
    }

    #[test]
    fn haptic_streaming_clears_rumble_bits_but_keeps_triggers_and_light() {
        let weapon = Trigger::Weapon { start: 2, end: 6, strength: 8 };
        let out = Out {
            motors: Motors { low: 0xFF00, high: 0x8000, left: u16::MAX, right: u16::MAX },
            light: Some([0x11, 0x22, 0x33]),
            triggers: [Trigger::Off, weapon],
            haptics: true,
            speaker: None,
        };
        for (bluetooth, block) in [(false, 1), (true, 3)] {
            let r = report(Sony::DualSense, bluetooth, 78, &out, true);
            assert_eq!(r[block], dualsense::RIGHT_TRIGGER, "no rumble bits; right trigger only");
            assert_eq!((r[block + 2], r[block + 3]), (0, 0), "grip motor bytes stay clear");
            assert_eq!(r[block + 10..][..11], encode(weapon), "right trigger effect kept");
            assert!(r[block + 21..][..11].iter().all(|&b| b == 0), "off left trigger stays clear");
            assert_eq!(r[block + 1], dualsense::LIGHT_BAR, "light bar still set");
            assert_eq!(&r[block + 44..block + 47], &[0x11, 0x22, 0x33]);
        }
        let quiet = report(Sony::DualSense, false, 48, &Out { haptics: true, ..Out::default() }, false);
        assert_eq!(quiet[1], 0, "haptics with nothing else sends no output flags");
        assert!(quiet[2..48].iter().all(|&b| b == 0));
        let before = Out { haptics: true, ..Out::default() };
        let after = Out { haptics: false, ..Out::default() };
        assert!(due(&before, &after, Some(std::time::Duration::ZERO)), "leaving haptics mode goes out at once");
    }
}
