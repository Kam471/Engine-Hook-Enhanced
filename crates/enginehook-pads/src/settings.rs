//! The player's pad options. Each is an `ENGINEHOOK_*` value the launcher
//! writes; each is read once, here, the first time somebody asks.

use std::sync::LazyLock;

use crate::motors::Allowed;

/// Which PlayStation pads are read (`ENGINEHOOK_DUALSENSE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// None (`0`).
    Off,
    /// Unless a pad XInput reads may be another program's translation of one
    /// (no value).
    Auto,
    /// Always, also beside such a pad (`1`).
    Both,
}

impl Mode {
    /// The value's meaning (pure).
    pub fn of(value: Option<&str>) -> Mode {
        match value {
            Some("0") => Mode::Off,
            Some("1") => Mode::Both,
            _ => Mode::Auto,
        }
    }
}

pub(crate) fn sony() -> Mode {
    static MODE: LazyLock<Mode> = LazyLock::new(|| Mode::of(std::env::var("ENGINEHOOK_DUALSENSE").ok().as_deref()));
    *MODE
}

/// Any other HID pad is read, unless `ENGINEHOOK_GENERIC_PADS=0`.
pub(crate) fn generic() -> bool {
    static ON: LazyLock<bool> =
        LazyLock::new(|| std::env::var_os("ENGINEHOOK_GENERIC_PADS").is_none_or(|v| v != "0"));
    *ON
}

/// The pads with a reader of their own (Stadia), unless `ENGINEHOOK_HID_PADS=0`.
pub(crate) fn own_readers() -> bool {
    static ON: LazyLock<bool> = LazyLock::new(|| std::env::var_os("ENGINEHOOK_HID_PADS").is_none_or(|v| v != "0"));
    *ON
}

/// `ENGINEHOOK_PAD_BUTTONS`: the player's own button numbers for a generic pad.
pub(crate) fn buttons() -> Option<&'static str> {
    static TEXT: LazyLock<Option<String>> =
        LazyLock::new(|| std::env::var("ENGINEHOOK_PAD_BUTTONS").ok().filter(|t| !t.trim().is_empty()));
    TEXT.as_deref()
}

/// The motors that may run: all unless the player turned some off.
pub fn motors() -> Allowed {
    static ALLOWED: LazyLock<Allowed> = LazyLock::new(|| {
        let vibration = std::env::var("ENGINEHOOK_PAD_VIBRATION").ok();
        let triggers = std::env::var("ENGINEHOOK_PAD_TRIGGER_MOTORS").ok();
        motors_wanted(vibration.as_deref(), triggers.as_deref())
    });
    *ALLOWED
}

/// `ENGINEHOOK_PAD_VIBRATION`: `0` or `off` stops every motor, those in the
/// triggers too; `ENGINEHOOK_PAD_TRIGGER_MOTORS` those alone (pure).
fn motors_wanted(vibration: Option<&str>, triggers: Option<&str>) -> Allowed {
    let grips = unless_off(vibration);
    Allowed { grips, triggers: grips && unless_off(triggers) }
}

/// The light bar when the player chose none: what is shown before the title's
/// first order and after it gave the light back, which on the console is the
/// system's colour for the first player. That it is blue is well documented;
/// this strength is the Linux driver's for the same pad (`hid-playstation.c`,
/// by Sony), no measured value of the console (SDL uses half of it).
pub(crate) const LIGHT: [u8; 3] = [0x00, 0x00, 0x80];

/// The light bar the player chose; `None`: the pad's own light stays.
pub(crate) fn light() -> Option<[u8; 3]> {
    static CHOSEN: LazyLock<Option<[u8; 3]>> =
        LazyLock::new(|| light_wanted(std::env::var("ENGINEHOOK_PAD_LIGHT").ok().as_deref()));
    *CHOSEN
}

/// `ENGINEHOOK_PAD_LIGHT` (pure): `0` or `off` leaves the pad's own light,
/// six hexadecimal digits are red, green and blue, anything else and no value
/// are [`LIGHT`].
fn light_wanted(value: Option<&str>) -> Option<[u8; 3]> {
    let Some(value) = value.map(str::trim) else { return Some(LIGHT) };
    if value == "0" || value.eq_ignore_ascii_case("off") {
        return None;
    }
    let digits = value.len() == 6 && value.bytes().all(|b| b.is_ascii_hexdigit());
    let colour = u32::from_str_radix(value, 16).ok().filter(|_| digits);
    Some(colour.map_or(LIGHT, |rgb| [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8]))
}

/// Whether trigger effects (resistance, a gun's trigger, vibration by zone)
/// are done: on unless `ENGINEHOOK_PAD_TRIGGER_EFFECTS` is `0` or `off`.
pub(crate) fn trigger_effects() -> bool {
    static ON: LazyLock<bool> =
        LazyLock::new(|| unless_off(std::env::var("ENGINEHOOK_PAD_TRIGGER_EFFECTS").ok().as_deref()));
    *ON
}

/// Whether the right trigger has its notch in vehicles and the vehicle keeps
/// to the speed of the road below it: on unless `ENGINEHOOK_PAD_SPEED_LIMITER`
/// is `0` or `off`. One option for both, as in the title's PS5 build.
pub(crate) fn speed_limiter() -> bool {
    static ON: LazyLock<bool> =
        LazyLock::new(|| unless_off(std::env::var("ENGINEHOOK_PAD_SPEED_LIMITER").ok().as_deref()));
    *ON
}

/// On, unless the value is `0` or `off` (pure).
fn unless_off(value: Option<&str>) -> bool {
    !matches!(value.map(str::trim), Some("0" | "off"))
}

/// Whether the title's own lights are shown on the light bar: on unless
/// `ENGINEHOOK_PAD_TITLE_LIGHT` is `0` or `off`. With the light bar off
/// ([`light`] is `None`) they are not shown either.
pub(crate) fn title_light() -> bool {
    static ON: LazyLock<bool> =
        LazyLock::new(|| unless_off(std::env::var("ENGINEHOOK_PAD_TITLE_LIGHT").ok().as_deref()));
    *ON
}

/// `ENGINEHOOK_PAD_TOUCHPAD=0` leaves the touchpad to its click alone.
pub(crate) fn touchpad() -> bool {
    static ON: LazyLock<bool> =
        LazyLock::new(|| unless_off(std::env::var("ENGINEHOOK_PAD_TOUCHPAD").ok().as_deref()));
    *ON
}


/// `ENGINEHOOK_GAMEPAD_SHIM=1`: XInput pads are read through Microsoft
/// GameInput's own XInput.
pub fn shim() -> bool {
    static ON: LazyLock<bool> = LazyLock::new(|| std::env::var_os("ENGINEHOOK_GAMEPAD_SHIM").is_some_and(|v| v == "1"));
    *ON
}

/// `ENGINEHOOK_GAMEPAD_LOG=1`: one line for each XInput slot's first answer.
pub(crate) fn xinput_log() -> bool {
    static ON: LazyLock<bool> = LazyLock::new(|| std::env::var_os("ENGINEHOOK_GAMEPAD_LOG").is_some_and(|v| v == "1"));
    *ON
}

/// `ENGINEHOOK_PAD_LOG`: what a pad with a reader of its own sends.
pub(crate) fn reports_log() -> bool {
    static ON: LazyLock<bool> = LazyLock::new(|| std::env::var_os("ENGINEHOOK_PAD_LOG").is_some_and(|v| v != "0"));
    *ON
}

fn setting(names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| std::env::var(name).ok())
}

/// The strength a pad's grip motors are driven at (`ENGINEHOOK_PAD_RUMBLE_GAIN`,
/// 0 to 2, default 1). Ported from Tequila's vibration gain controls.
pub fn rumble_gain() -> f32 {
    static GAIN: LazyLock<f32> =
        LazyLock::new(|| motor_gain(setting(&["ENGINEHOOK_PAD_RUMBLE_GAIN"]).as_deref()));
    *GAIN
}

/// The strength a pad's trigger motors are driven at
/// (`ENGINEHOOK_PAD_TRIGGER_RUMBLE_GAIN`, with Tequila's
/// `LARP_TRIGGER_RUMBLE_GAIN` accepted as a fallback; 0 to 2, default 1).
pub fn trigger_rumble_gain() -> f32 {
    static GAIN: LazyLock<f32> = LazyLock::new(|| {
        motor_gain(
            setting(&["ENGINEHOOK_PAD_TRIGGER_RUMBLE_GAIN", "LARP_TRIGGER_RUMBLE_GAIN"]).as_deref(),
        )
    });
    *GAIN
}

fn motor_gain(value: Option<&str>) -> f32 {
    value
        .and_then(|s| s.trim().parse::<f32>().ok())
        .filter(|g| g.is_finite())
        .map_or(1.0, |g| g.clamp(0.0, 2.0))
}

/// How hard the title's adaptive trigger effects push
/// (`ENGINEHOOK_PAD_TRIGGER_STRENGTH`; Tequila's `LARP_DS_TRIGGER_STRENGTH`
/// is accepted too): `strong` (default), `medium`, `weak` or `off`.
pub fn trigger_strength() -> crate::trigger::Strength {
    static STRENGTH: LazyLock<crate::trigger::Strength> = LazyLock::new(|| {
        let raw = setting(&["ENGINEHOOK_PAD_TRIGGER_STRENGTH", "LARP_DS_TRIGGER_STRENGTH"]);
        let strength = crate::trigger::Strength::parse(raw.as_deref());
        if strength != crate::trigger::Strength::Strong {
            tracing::info!(?strength, "adaptive trigger strength");
        }
        strength
    });
    *STRENGTH
}

/// Extra steps above the title's adaptive trigger effect for the DualSense
/// (`ENGINEHOOK_PAD_TRIGGER_BOOST`; Tequila's `LARP_DS_TRIGGER_BOOST` is
/// accepted too): 0 to 10 steps, or 11 to 20 in Tequila's menu scale.
pub fn trigger_boost() -> u8 {
    static BOOST: LazyLock<u8> = LazyLock::new(|| {
        let raw = setting(&["ENGINEHOOK_PAD_TRIGGER_BOOST", "LARP_DS_TRIGGER_BOOST"]);
        let step = crate::trigger::parse_boost(raw.as_deref());
        if step > 0 {
            tracing::info!(step, "adaptive trigger boost above the title's effect");
        }
        step
    });
    *BOOST
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_motors_or_those_in_the_triggers_can_be_turned_off() {
        let allowed = |grips, triggers| Allowed { grips, triggers };
        assert_eq!(motors_wanted(None, None), allowed(true, true));
        assert_eq!(motors_wanted(Some("1"), Some("1")), allowed(true, true));
        assert_eq!(motors_wanted(None, Some(" 0 ")), allowed(true, false));
        assert_eq!(motors_wanted(Some("0"), Some("1")), allowed(false, false));
    }

    #[test]
    fn the_light_is_a_colour_a_default_or_the_pads_own() {
        assert_eq!(light_wanted(None), Some(LIGHT));
        assert_eq!(light_wanted(Some("0")), None);
        assert_eq!(light_wanted(Some(" Off ")), None);
        assert_eq!(light_wanted(Some("ff8000")), Some([0xFF, 0x80, 0x00]));
        assert_eq!(light_wanted(Some("000000")), Some([0, 0, 0]), "dark is a colour too");
        for wrong in ["", "ff80", "ff80001", "red", "+f8000", "0x8000"] {
            assert_eq!(light_wanted(Some(wrong)), Some(LIGHT), "{wrong}");
        }
    }

    #[test]
    fn motor_gain_defaults_to_full_and_rejects_bad_values() {
        for raw in [None, Some(""), Some("bad"), Some("NaN"), Some("inf"), Some("-inf")] {
            assert_eq!(motor_gain(raw), 1.0, "{raw:?}");
        }
        for (value, gain) in [("-1", 0.0), ("0", 0.0), (" 0.5 ", 0.5), ("2", 2.0), ("5", 2.0)] {
            assert_eq!(motor_gain(Some(value)), gain, "{value}");
        }
    }

    #[test]
    fn the_titles_lights_the_trigger_effects_and_the_touchpad_can_be_turned_off() {
        assert!(unless_off(None) && unless_off(Some("1")) && unless_off(Some("")));
        assert!(!unless_off(Some("0")) && !unless_off(Some(" off ")));
    }
}
