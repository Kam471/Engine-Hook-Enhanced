//! The motors an Xbox One or Series pad has in its triggers, turned by what the
//! player's vehicle does. The title sets its own two trigger levels to zero
//! before it hands them on, so without this they never run.
//!
//! - left: a light hum while braking, and pulses when wheels slip or lock;
//! - right: wheelspin, sliding sideways, a pulse at each upshift (guessed from
//!   the speed), the shake of a damaged engine;
//! - both: a short pulse on impacts and landings.
//!
//! The model is ImpulseTriggersVI's by okone1995, through Darner and Tequila
//! v1.0.0 (`tequila-input/src/impulse`, GPL-3.0-or-later). Here is what knows no
//! title: the model, and its levels for the pads ([`crate::Pads`]). What the
//! vehicle does is read by the adapter's `impulse`, after the title's scripts.
//!
//! How strong is the player's ([`set_strength`], a row of the F10 menu), times the
//! launcher's trigger rumble strength. `ENGINEHOOK_IMPULSE_TRIGGERS=0`: off.
//! `ENGINEHOOK_IMPULSE_GAIN`: 0 to 2 (1), on top. `ENGINEHOOK_PAD_TRIGGER_MOTORS=0` leaves the motors alone altogether.

use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::Instant;

/// The levels end when none came for so long: the title's scripts stand still.
const STALE_MS: u64 = 250;
/// Readings closer than this are one: the title runs its scripts in several
/// parts a frame.
const APART_MS: u64 = 8;
/// A pad is told of new levels at most this often.
/// A pad on Bluetooth falls behind what comes faster.
pub(crate) const EVERY_MS: u64 = 30;
/// A level this close to the last is the same to a finger.
const SAME: u16 = 2600;
/// Shorter in the air than this is a bump of the road, no landing.
const AIR_MS: u64 = 200;
/// The next upshift is felt no sooner: a speed that wavers about a gear's end
/// is no row of shifts.
const SHIFTS_APART_MS: u64 = 1000;

/// There is one pad with trigger motors, its game is in front and not paused.
static WANTED: AtomicBool = AtomicBool::new(false);
static QUIET: AtomicBool = AtomicBool::new(false);
/// The player's strength in percent; none until it is asked for.
static STRENGTH: AtomicU8 = AtomicU8::new(0);
/// How far its triggers are held, `f32` bits.
static THROTTLE: AtomicU32 = AtomicU32::new(0);
static BRAKE: AtomicU32 = AtomicU32::new(0);
/// The last levels, `f32` bits, and when they came.
static LEFT: AtomicU32 = AtomicU32::new(0);
static RIGHT: AtomicU32 = AtomicU32::new(0);
static TOLD: AtomicU64 = AtomicU64::new(0);
static READ: AtomicU64 = AtomicU64::new(0);
static MODEL: Mutex<Engine> = Mutex::new(Engine::NEW);

fn asked(names: [&str; 2]) -> Option<String> {
    names.into_iter().find_map(|name| std::env::var(name).ok())
}

fn on(text: Option<&str>) -> bool {
    !text.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
}

pub fn enabled() -> bool {
    static ON: LazyLock<bool> = LazyLock::new(|| on(asked(["ENGINEHOOK_IMPULSE_TRIGGERS", "LARP_IMPULSE_TRIGGERS"]).as_deref()));
    *ON && crate::settings::motors().triggers
}

fn gain_of(text: Option<&str>) -> f32 {
    text.and_then(|v| v.trim().parse::<f32>().ok()).filter(|g| g.is_finite()).map_or(1.0, |g| g.clamp(0.0, 2.0))
}

/// The player's strength in percent; 0: nothing is read and the motors rest.
pub fn set_strength(percent: u8) {
    STRENGTH.store(percent.min(100), Ordering::Relaxed);
}

/// Whether the trigger motors are asked for at all. Without, no pad leaves
/// XInput (`xinput::trigger_motors`).
pub(crate) fn asked_for() -> bool {
    STRENGTH.load(Ordering::Relaxed) != 0
}

/// All that makes the model stronger or weaker.
fn gain() -> f32 {
    f32::from(STRENGTH.load(Ordering::Relaxed)) / 100.0 * crate::settings::trigger_rumble_gain() * own_gain()
}

/// A trigger motor's level by the title's own effects, at the player's strength.
pub(crate) fn softened(level: u16) -> u16 {
    (f32::from(level) * f32::from(STRENGTH.load(Ordering::Relaxed)) / 100.0 * crate::settings::trigger_rumble_gain()).min(f32::from(u16::MAX)) as u16
}

fn own_gain() -> f32 {
    static GAIN: LazyLock<f32> = LazyLock::new(|| gain_of(asked(["ENGINEHOOK_IMPULSE_GAIN", "LARP_IMPULSE_GAIN"]).as_deref()));
    *GAIN
}

/// Milliseconds since the first ask, never 0.
fn now_ms() -> u64 {
    static START: LazyLock<Instant> = LazyLock::new(Instant::now);
    START.elapsed().as_millis() as u64 + 1
}

/// The game is not in front, or paused, or shows its map: the triggers rest and
/// nothing is read.
pub fn set_quiet(quiet: bool) {
    QUIET.store(quiet, Ordering::Relaxed);
}

/// The one pad these motors are for, as last read; `None`: there is none, or more.
pub(crate) fn pad(triggers: Option<(f32, f32)>) {
    let (left, right) = triggers.unwrap_or_default();
    BRAKE.store(left.to_bits(), Ordering::Relaxed);
    THROTTLE.store(right.to_bits(), Ordering::Relaxed);
    WANTED.store(triggers.is_some(), Ordering::Relaxed);
}

/// How far the pad's triggers are held: the gas and the brake.
pub fn pedals() -> (f32, f32) {
    (f32::from_bits(THROTTLE.load(Ordering::Relaxed)), f32::from_bits(BRAKE.load(Ordering::Relaxed)))
}

/// The time of a reading that [`told`] wants now, `None` for no reading: no pad
/// would feel it, or this moment was read.
pub fn due() -> Option<u64> {
    if !WANTED.load(Ordering::Relaxed) || QUIET.load(Ordering::Relaxed) || STRENGTH.load(Ordering::Relaxed) == 0 {
        return None;
    }
    let (now, last) = (now_ms(), READ.load(Ordering::Relaxed));
    (now >= last + APART_MS && READ.compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed).is_ok()).then_some(now)
}

/// The vehicle now, by a [`due`] reading ([`Sample::default`] on foot).
pub fn told(sample: &Sample) {
    let (left, right) = MODEL.lock().unwrap_or_else(crate::kept).update(sample, &Config::with_gain(gain()));
    strong_said(sample, left, right);
    LEFT.store(left.to_bits(), Ordering::Relaxed);
    RIGHT.store(right.to_bits(), Ordering::Relaxed);
    TOLD.store(sample.now_ms, Ordering::Relaxed);
}

/// A strong shake in the log with what it came from, at most one in two seconds
/// and the first 40: a player who finds it too much can then be answered.
fn strong_said(sample: &Sample, left: f32, right: f32) {
    static LAST: AtomicU64 = AtomicU64::new(0);
    static SAID: AtomicU8 = AtomicU8::new(0);
    if left.max(right) < 0.15 || SAID.load(Ordering::Relaxed) >= 40 || sample.now_ms < LAST.load(Ordering::Relaxed) + 2000 {
        return;
    }
    LAST.store(sample.now_ms, Ordering::Relaxed);
    SAID.fetch_add(1, Ordering::Relaxed);
    tracing::info!(
        left, right, speed = sample.speed, throttle = sample.throttle, brake = sample.brake, airborne = sample.airborne,
        engine = sample.engine_health, slip = ?sample.slip, "impulse triggers: a strong shake"
    );
}

fn level(level: f32, told: u64, now: u64) -> u16 {
    if now.saturating_sub(told) >= STALE_MS || !level.is_finite() { 0 } else { (level.clamp(0.0, 1.0) * f32::from(u16::MAX)) as u16 }
}

/// The left and the right trigger's motor now.
pub(crate) fn levels() -> [u16; 2] {
    if QUIET.load(Ordering::Relaxed) || STRENGTH.load(Ordering::Relaxed) == 0 || !enabled() {
        return [0; 2];
    }
    let (told, now) = (TOLD.load(Ordering::Relaxed), now_ms());
    if told == 0 {
        return [0; 2];
    }
    [&LEFT, &RIGHT].map(|side| level(f32::from_bits(side.load(Ordering::Relaxed)), told, now))
}

/// Whether a finger could tell `new` from `old`; a motor that starts or stops always.
pub(crate) fn differs(old: [u16; 2], new: [u16; 2]) -> bool {
    old.into_iter().zip(new).any(|(a, b)| (a == 0) != (b == 0) || a.abs_diff(b) > SAME)
}

/// What the wheels tell the feedback.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Slip {
    /// How hard the driven wheels spin, 0 to 1 (0: none does).
    pub drive: f32,
    /// The hardest braking slip, 0 to 1.
    pub brake: f32,
    /// How far the driven wheels slide sideways.
    pub side: f32,
}

/// One reading of the player's vehicle.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sample {
    /// The player is in a vehicle.
    pub valid: bool,
    pub airborne: bool,
    /// m/s.
    pub speed: f32,
    /// Speed in the vehicle's frame: right, forward, up (m/s).
    pub local: [f32; 3],
    /// 0 to 1.
    pub engine_health: f32,
    pub throttle: f32,
    pub brake: f32,
    pub now_ms: u64,
    /// The wheels' own slip; none: go by the body.
    pub slip: Option<Slip>,
}

/// The feedback's tuning (the defaults of the model this is ported from).
#[derive(Clone, Copy, Debug)]
struct Config {
    gain: f32,
    brake_gain: f32,
    abs_freq_hz: f32,
    abs_min_brake: f32,
    abs_gain: f32,
    abs_min_decel: f32,
    abs_min_slip_deg: f32,
    launch_min_throttle: f32,
    launch_gain: f32,
    launch_min_speed: f32,
    launch_max_speed: f32,
    drift_min_angle: f32,
    drift_gain: f32,
    drift_min_speed: f32,
    wheel_drive_gain: f32,
    wheel_side_gain: f32,
    wheel_abs_gain: f32,
    shift_gain: f32,
    damage_gain: f32,
    damage_freq_hz: f32,
    impact_gain: f32,
    landing_gain: f32,
    motor_floor: f32,
    max_trigger: f32,
}

impl Config {
    fn with_gain(gain: f32) -> Self {
        Self {
            gain,
            brake_gain: 0.14,
            abs_freq_hz: 15.0,
            abs_min_brake: 0.55,
            abs_gain: 0.25,
            abs_min_decel: 3.0,
            abs_min_slip_deg: 6.0,
            launch_min_throttle: 0.75,
            launch_gain: 0.45,
            launch_min_speed: 1.0,
            launch_max_speed: 22.0,
            drift_min_angle: 8.0,
            drift_gain: 0.55,
            // About 29 km/h: below it a slow vehicle that steers by its rear
            // wheels (a forklift) slides sideways at its centre in every turn.
            drift_min_speed: 8.0,
            wheel_drive_gain: 0.55,
            wheel_side_gain: 0.35,
            wheel_abs_gain: 0.35,
            shift_gain: 0.28,
            damage_gain: 0.22,
            damage_freq_hz: 9.0,
            impact_gain: 0.60,
            landing_gain: 0.55,
            motor_floor: 0.08,
            max_trigger: 1.0,
        }
    }
}

/// A pulse that fades linearly from `strength` to 0 over `[start, end)`.
#[derive(Clone, Copy, Debug, Default)]
struct Pulse {
    start: u64,
    end: u64,
    strength: f32,
}

impl Pulse {
    const NONE: Self = Self { start: 0, end: 0, strength: 0.0 };

    fn at(&self, now: u64) -> f32 {
        if self.end <= self.start || now >= self.end {
            return 0.0;
        }
        let t = (now.saturating_sub(self.start)) as f32 / (self.end - self.start) as f32;
        self.strength * (1.0 - t.clamp(0.0, 1.0))
    }

    fn start(now: u64, ms: u64, strength: f32) -> Self {
        Self { start: now, end: now + ms, strength }
    }
}

/// The vehicle feedback model: trigger levels from successive readings.
#[derive(Clone, Copy, Debug, Default)]
struct Engine {
    have_prev: bool,
    prev_ms: u64,
    prev_speed: f32,
    prev_forward: f32,
    prev_vertical: f32,
    a_long: f32,
    was_air: bool,
    /// Since when it is in the air.
    air_ms: u64,
    prev_gear: u32,
    /// No upshift is felt before.
    shift_from: u64,
    abs_phase: f32,
    damage_phase: f32,
    /// The wheels' part of each trigger, eased in and out.
    wheel_lt: f32,
    wheel_rt: f32,
    shift: Pulse,
    impact: Pulse,
    landing: Pulse,
}

/// A gear guessed from the speed (m/s), for upshift pulses.
fn gear_for_speed(speed: f32) -> u32 {
    match speed {
        s if s < 5.0 => 1,
        s if s < 12.0 => 2,
        s if s < 22.0 => 3,
        s if s < 35.0 => 4,
        _ => 5,
    }
}

const TAU: f32 = std::f32::consts::TAU;

/// How far `v` is from `onset` to `full`, 0 to 1, eased at both ends.
fn eased(v: f32, onset: f32, full: f32) -> f32 {
    let t = ((v - onset) / (full - onset)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `now` moved towards `to` over `dt` seconds, with one time constant up and one down.
fn follow(now: f32, to: f32, dt: f32, up: f32, down: f32) -> f32 {
    now + (to - now) * (1.0 - (-dt / if to > now { up } else { down }).exp())
}

impl Engine {
    const NEW: Self = Self {
        have_prev: false,
        prev_ms: 0,
        prev_speed: 0.0,
        prev_forward: 0.0,
        prev_vertical: 0.0,
        a_long: 0.0,
        was_air: false,
        air_ms: 0,
        prev_gear: 0,
        shift_from: 0,
        abs_phase: 0.0,
        damage_phase: 0.0,
        wheel_lt: 0.0,
        wheel_rt: 0.0,
        shift: Pulse::NONE,
        impact: Pulse::NONE,
        landing: Pulse::NONE,
    };

    fn reset(&mut self) {
        *self = Self::default();
    }

    /// The left and right trigger levels for this reading.
    fn update(&mut self, s: &Sample, c: &Config) -> (f32, f32) {
        if !s.valid {
            self.reset();
            return (0.0, 0.0);
        }
        let [lateral, forward, vertical] = s.local;
        if !self.have_prev {
            *self = Self {
                have_prev: true,
                prev_ms: s.now_ms,
                prev_speed: s.speed,
                prev_forward: forward,
                prev_vertical: vertical,
                was_air: s.airborne,
                air_ms: s.now_ms,
                prev_gear: gear_for_speed(s.speed),
                ..Self::default()
            };
            return (0.0, 0.0);
        }
        let mut dt = s.now_ms.saturating_sub(self.prev_ms) as f32 / 1000.0;
        if dt <= 0.0001 || dt > 0.15 {
            dt = 1.0 / 60.0;
        }
        self.prev_ms = s.now_ms;

        let speed = s.speed.max(0.0);
        let slip = lateral.abs().atan2(forward.abs().max(2.5)).to_degrees();
        let raw_long = (forward - self.prev_forward) / dt;
        self.a_long += (raw_long.clamp(-60.0, 60.0) - self.a_long) * 0.25;

        let drop = self.prev_speed - speed;
        if !s.airborne && drop > 5.0 {
            self.impact = Pulse::start(s.now_ms, 250, c.impact_gain * (drop / 20.0).clamp(0.3, 1.0));
        }
        if s.airborne && !self.was_air {
            self.air_ms = s.now_ms;
        }
        if self.was_air && !s.airborne && s.now_ms.saturating_sub(self.air_ms) >= AIR_MS {
            self.landing = Pulse::start(
                s.now_ms,
                180,
                c.landing_gain * (self.prev_vertical.abs() / 15.0).clamp(0.2, 1.0),
            );
        }
        let gear = gear_for_speed(speed);
        if gear > self.prev_gear && s.throttle > 0.25 && s.now_ms >= self.shift_from {
            self.shift_from = s.now_ms + SHIFTS_APART_MS;
            self.shift = Pulse::start(s.now_ms, 120, c.shift_gain * s.throttle);
        }
        self.prev_gear = gear;

        let throttle = s.throttle.clamp(0.0, 1.0);
        let brake = s.brake.clamp(0.0, 1.0);

        // Left: a light hum while braking, and ABS pulses.
        let mut lt = 0.0f32;
        if !s.airborne && brake > 0.18 && speed > 3.0 {
            lt = c.brake_gain * brake;
        }
        // The strength of the ABS pulses: by the wheels' slip, or by how the body slows.
        let abs = if let Some(w) = &s.slip {
            let to = if !s.airborne && brake > 0.1 && speed > 3.0 { eased(w.brake, 0.08, 0.55) } else { 0.0 };
            self.wheel_lt = follow(self.wheel_lt, to, dt, 0.06, 0.12);
            if self.wheel_lt > 0.002 { c.wheel_abs_gain * self.wheel_lt } else { 0.0 }
        } else if !s.airborne
            && brake > c.abs_min_brake
            && speed > 3.0
            && (self.a_long < -c.abs_min_decel || slip > c.abs_min_slip_deg)
        {
            c.abs_gain * brake
        } else {
            0.0
        };
        if abs > 0.0 {
            self.abs_phase += TAU * c.abs_freq_hz.max(1.0) * dt;
            if self.abs_phase > TAU {
                self.abs_phase -= TAU;
            }
            lt = lt.max(abs * (0.5 + 0.5 * self.abs_phase.sin()));
        }

        // Right: launch slip, drift, upshifts and engine damage.
        let mut rt = 0.0f32;
        if let Some(w) = &s.slip {
            let mut to = 0.0f32;
            if !s.airborne && throttle > 0.1 && w.drive > 0.0 {
                let even = ((w.drive - 0.10) / 0.75).clamp(0.0, 1.0);
                // Half as strong from 25 m/s on.
                let fast = 1.0 - 0.5 * eased(speed, 5.0, 25.0);
                to = c.wheel_drive_gain * (0.55 * even + 0.45 * eased(w.drive, 0.10, 0.85)) * fast;
            }
            if !s.airborne && speed > c.drift_min_speed {
                to = to.max(c.wheel_side_gain * eased(w.side, 0.25, 0.75) * (speed / 15.0).clamp(0.0, 1.0));
            }
            self.wheel_rt = follow(self.wheel_rt, to, dt, 0.16, 0.26);
            rt = self.wheel_rt;
        } else {
            (self.wheel_lt, self.wheel_rt) = (0.0, 0.0);
        }
        if s.slip.is_none()
            && !s.airborne
            && throttle > c.launch_min_throttle
            && speed >= c.launch_min_speed
            && speed < c.launch_max_speed
            && self.a_long > 1.0
        {
            rt = rt.max(c.launch_gain * throttle * ((self.a_long - 1.0) / 5.0).clamp(0.0, 1.0));
        }
        if s.slip.is_none() && !s.airborne && speed > c.drift_min_speed && slip > c.drift_min_angle {
            let angle = ((slip - c.drift_min_angle) / (35.0 - c.drift_min_angle).max(1.0)).clamp(0.0, 1.0);
            rt = rt.max(c.drift_gain * angle * (speed / 15.0).clamp(0.0, 1.0));
        }
        if s.engine_health < 0.4 && throttle > 0.1 {
            self.damage_phase += TAU * c.damage_freq_hz * dt;
            if self.damage_phase > TAU {
                self.damage_phase -= TAU;
            }
            rt = rt.max(
                c.damage_gain * ((0.4 - s.engine_health) / 0.4) * throttle * (0.5 + 0.5 * self.damage_phase.sin()),
            );
        }
        rt = rt.max(self.shift.at(s.now_ms));
        let both = self.impact.at(s.now_ms).max(self.landing.at(s.now_ms));
        lt = lt.max(both);
        rt = rt.max(both);

        self.prev_speed = speed;
        self.prev_forward = forward;
        self.prev_vertical = vertical;
        self.was_air = s.airborne;
        (shape(lt, c), shape(rt, c))
    }
}

/// Gain, a cut-off below 0.02, a floor the motors can be felt at, and the cap.
fn shape(v: f32, c: &Config) -> f32 {
    if v.is_nan() || v <= 0.0 || c.gain <= 0.0 {
        return 0.0;
    }
    let v = v * c.gain;
    if v < 0.02 {
        return 0.0;
    }
    v.max(c.motor_floor).clamp(0.0, c.max_trigger)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car(ms: u64, speed: f32, forward: f32, lateral: f32, throttle: f32, brake: f32) -> Sample {
        Sample {
            valid: true,
            airborne: false,
            speed,
            local: [lateral, forward, 0.0],
            engine_health: 1.0,
            throttle,
            brake,
            now_ms: ms,
            slip: None,
        }
    }

    fn run(samples: &[Sample]) -> Vec<(f32, f32)> {
        let mut e = Engine::default();
        let c = Config::with_gain(1.0);
        samples.iter().map(|s| e.update(s, &c)).collect()
    }

    #[test]
    fn on_foot_and_the_first_reading_are_silent() {
        assert_eq!(run(&[Sample::default()]), [(0.0, 0.0)]);
        assert_eq!(run(&[car(0, 20.0, 20.0, 0.0, 1.0, 0.0)]), [(0.0, 0.0)]);
    }

    #[test]
    fn steady_cruise_is_silent() {
        let s: Vec<_> = (0..60).map(|i| car(i * 16, 20.0, 20.0, 0.0, 0.3, 0.0)).collect();
        assert!(run(&s).iter().all(|&m| m == (0.0, 0.0)));
    }

    #[test]
    fn light_braking_hums_the_left_trigger_only() {
        let s: Vec<_> = (0..10).map(|i| car(i * 16, 20.0, 20.0, 0.0, 0.0, 0.4)).collect();
        let last = *run(&s).last().unwrap();
        // 0.14 x 0.4 is below the floor the motor is felt at, so the floor.
        assert_eq!(last, (0.08, 0.0));
    }

    #[test]
    fn hard_braking_that_slows_the_car_pulses() {
        // 1 m/s lost per 16 ms reading: about 60 m/s² of deceleration.
        let s: Vec<_> =
            (0..40).map(|i| car(i * 16, 30.0 - i as f32, 30.0 - i as f32, 0.0, 0.0, 1.0)).collect();
        let left: Vec<f32> = run(&s).iter().skip(5).map(|m| m.0).collect();
        let (lo, hi) = left.iter().fold((f32::MAX, 0.0f32), |(a, b), &v| (a.min(v), b.max(v)));
        assert!(hi > 0.2 && hi - lo > 0.05, "ABS should pulse: {left:?}");
    }

    #[test]
    fn a_drift_rumbles_the_right_trigger() {
        let s: Vec<_> = (0..10).map(|i| car(i * 16, 15.0, 10.0, 8.0, 0.5, 0.0)).collect();
        let last = *run(&s).last().unwrap();
        assert!(last.1 > 0.2, "{last:?}");
        assert_eq!(last.0, 0.0);
    }

    #[test]
    fn a_slow_turn_sliding_at_the_centre_is_no_drift() {
        // A rear-steered forklift turning at 6 m/s: its centre slides sideways
        // well past the drift angle, with no throttle (the game drives it).
        let s: Vec<_> = (0..30).map(|i| car(i * 16, 6.0, 4.5, 4.0, 0.0, 0.0)).collect();
        assert!(run(&s).iter().all(|&m| m == (0.0, 0.0)), "{:?}", run(&s));
    }

    #[test]
    fn an_impact_pulses_both_and_fades() {
        let mut s: Vec<_> = (0..5).map(|i| car(i * 16, 25.0, 25.0, 0.0, 0.0, 0.0)).collect();
        s.push(car(80, 5.0, 5.0, 0.0, 0.0, 0.0));
        s.push(car(400, 5.0, 5.0, 0.0, 0.0, 0.0));
        let out = run(&s);
        let hit = out[5];
        assert!(hit.0 > 0.5 && hit.1 > 0.5, "{hit:?}");
        assert_eq!(out[6], (0.0, 0.0), "faded after 250 ms");
    }

    #[test]
    fn gain_zero_silences_and_weak_levels_are_cut() {
        let c = Config { gain: 0.0, ..Config::with_gain(1.0) };
        assert_eq!(shape(0.5, &c), 0.0);
        let c = Config::with_gain(1.0);
        assert_eq!(shape(0.01, &c), 0.0);
        assert_eq!(shape(0.03, &c), 0.08, "raised to the floor");
        assert_eq!(shape(2.0, &c), 1.0);
    }

    fn car_in_air(ms: u64, speed: f32, vertical: f32) -> Sample {
        Sample { airborne: true, local: [0.0, speed, vertical], ..car(ms, speed, speed, 0.0, 0.0, 0.0) }
    }

    fn peak(samples: &[Sample]) -> (f32, f32) {
        run(samples).into_iter().fold((0.0f32, 0.0f32), |(l, r), (a, b)| (l.max(a), r.max(b)))
    }

    #[test]
    fn landings_shifts_and_a_broken_engine_are_felt() {
        let shift: Vec<_> = (0..6).map(|i| car(i * 16, 11.0 + i as f32 * 0.4, 11.0 + i as f32 * 0.4, 0.0, 0.5, 0.0)).collect();
        assert!(peak(&shift).1 > 0.0 && peak(&shift).0 == 0.0);
        let damage: Vec<_> = (0..30).map(|i| Sample { engine_health: 0.1, ..car(i * 16, 10.0, 10.0, 0.0, 0.5, 0.0) }).collect();
        assert!(peak(&damage).1 > 0.0 && peak(&damage).0 == 0.0);
        let mut landing: Vec<_> = (0..15).map(|i| car_in_air(i * 16, 20.0, -12.0)).collect();
        landing.push(car(240, 20.0, 20.0, 0.0, 0.0, 0.0));
        let (l, r) = peak(&landing);
        assert!(l > 0.2 && r > 0.2);
    }

    #[test]
    fn bumps_and_a_wavering_speed_do_not_keep_it_shaking() {
        // A rough road: off the ground for one reading in four.
        let rough: Vec<_> = (0..200).map(|i| if i % 4 == 0 { car_in_air(i * 16, 20.0, -4.0) } else { car(i * 16, 20.0, 20.0, 0.0, 0.0, 0.0) }).collect();
        assert_eq!(peak(&rough), (0.0, 0.0));
        // About a gear's end for a second: one shift.
        let wavers: Vec<_> = (0..60).map(|i| { let v = 12.0 + if i % 2 == 0 { -0.1 } else { 0.1 }; car(i * 16, v, v, 0.0, 0.5, 0.0) }).collect();
        let felt = run(&wavers).iter().filter(|(_, r)| *r > 0.0).count();
        assert!((1..=8).contains(&felt), "one pulse of 120 ms, not {felt} readings");
    }

    /// With the wheels read, their slip decides and the body's speed does not.
    #[test]
    fn the_wheels_slip_goes_before_the_bodys_speed() {
        let with = |slip: Slip, throttle: f32, brake: f32| -> Vec<Sample> {
            // Gains speed as a launch does and slides as a drift does, to the body.
            let at = |i: u64| car(i * 16, 10.0 + i as f32 * 0.03, 10.0 + i as f32 * 0.03, 8.0, throttle, brake);
            (0..60).map(|i| Sample { slip: Some(slip), ..at(i) }).collect()
        };
        let grip = Slip::default();
        assert_eq!(peak(&with(grip, 1.0, 0.0)), (0.0, 0.0));
        let (l, r) = peak(&with(Slip { drive: 0.8, ..grip }, 1.0, 0.0));
        assert!(r > 0.15 && l == 0.0, "{l} {r}");
        let (l, r) = peak(&with(Slip { side: 0.8, ..grip }, 0.3, 0.0));
        assert!(r > 0.15 && l == 0.0, "{l} {r}");
        let (l, r) = peak(&with(Slip { brake: 1.0, ..grip }, 0.0, 1.0));
        assert!(l > 0.25 && r == 0.0, "{l} {r}");
    }

    #[test]
    fn the_triggers_rest_when_nothing_was_told_for_a_while() {
        assert_eq!(level(0.5, 1000, 1000 + STALE_MS - 1), 32767);
        assert_eq!(level(0.5, 1000, 1000 + STALE_MS), 0);
        assert_eq!(level(f32::NAN, 1000, 1001), 0);
        assert!(differs([0, 0], [1, 0]) && differs([1000, 0], [0, 0]));
        assert!(!differs([10_000, 0], [10_400, 0]) && differs([10_000, 0], [13_000, 0]));
    }

    #[test]
    fn its_strength_is_the_players() {
        assert_eq!([None, Some("0.5"), Some("9"), Some("x"), Some("-1")].map(gain_of), [1.0, 0.5, 2.0, 1.0, 0.0]);
        assert!(on(None) && on(Some("1")) && !on(Some(" 0 ")) && !on(Some("off")));
    }
}
