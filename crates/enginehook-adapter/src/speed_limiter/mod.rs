//! Seam `input/speed-limiter`: in a vehicle the right trigger has a notch,
//! and held below it the vehicle keeps to the speed of the road.
//!
//! The title has all of it: the notch's effect, the choice of its profile,
//! the flag that holds a speed and the gas that goes with it. In its PS5
//! build two decisions turn them on ([`notch`], [`limiter`]); in this build
//! they are left out, so the notch is turned off each frame and the flag
//! never set. The five calls redirected here put those two decisions back
//! where the title has everything they need, and only for a pad whose
//! triggers can push back ([`enginehook_pads::orders::speed_limiter`]).

mod install;
mod limiter;
mod notch;
#[cfg(test)]
mod tests;

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicUsize, Ordering};

use enginehook_contract::refusal::{Refusal, stop};
use enginehook_pads::orders;
use enginehook_telemetry::once;

pub use install::{audit, install, install_table};

/// Seam of the notch and the speed limiter.
pub const SEAM: &str = "input/speed-limiter";

const NOT_INSTALLED: Refusal = Refusal::new("speed-limiter-hook-without-install");
const NO_PROFILE: Refusal = Refusal::new("speed-limiter-no-profile");

/// A vehicle: its id and its class.
const VEHICLE_ID: usize = 0x9C;
const VEHICLE_CLASS: usize = 0xFA;
/// The vehicle data's flags, and the one that leaves the vehicle out.
const DATA_FLAGS: usize = 0x12;
const DATA_EXEMPT: u8 = 0x10;
/// The driving record: whose vehicle (the low four bits are its own), and
/// whether effects and limiter may be.
const DRIVING_VEHICLE: usize = 0x8;
const DRIVING_MAY: usize = 0x14D;
/// The two gears of a vehicle; none in either: it is between them.
const GEARS: [usize; 2] = [0x5D0, 0x5D8];
const NO_GEAR: u16 = 0xFFFF;
/// The driving state: its record, that it is busy, and the time of the wait
/// (row `stamp`).
const STATE_DRIVING: usize = 0x8;
const STATE_BUSY: usize = 0x28;
const STATE_SINCE: usize = 0x114;
/// The driving controls: the brake that goes with a held speed, and the flag
/// that holds the speed of the road.
const CONTROLS_BRAKE: usize = 0x3C;
const HOLD_ROAD_SPEED: u32 = 0x20;
/// The player's controls: the sources of the vehicle effects lie in them, and
/// each control has an index and a generation, four bytes apart.
const PLAYER_SOURCES: usize = 0x2C0;
const PLAYER_RECORDS: usize = 0x308;
const PLAYER_GENERATION: usize = 0x2A45;
const PLAYER_CONTROLS: usize = 0x2A50;
/// A trigger's source: the title's name of its type, the places of "is it of
/// this type" and "use this profile" in its table, and the profile found.
const TRIGGER_SOURCE: u32 = 0xBDD7_E983;
const IS_TYPE: usize = 0;
const USE_PROFILE: usize = 10;
const SOURCE_PROFILE: usize = 0x20;

/// The title's functions behind the redirected calls, those the hooks call,
/// and the variable they read. The names of the rows are in the same order
/// (`install::NAMES`).
#[derive(Clone, Copy)]
enum Title {
    NotchProfile,
    NotchGate,
    NotchSource,
    Drive,
    DriveUpdate,
    SetFlag,
    Blocked,
    MainView,
    IsCurrent,
    VehicleData,
    DrivingOf,
    GearsOf,
    PullIndex,
    ControlRecord,
    ControlInput,
    InputValue,
    InputFlags,
}

/// Set by `install`, before the title starts.
static TITLE: [AtomicUsize; 17] = [const { AtomicUsize::new(0) }; 17];

impl Title {
    fn at(self) -> usize {
        match TITLE[self as usize].load(Ordering::Acquire) {
            0 => stop(SEAM, NOT_INSTALLED),
            at => at,
        }
    }
}

/// The title's function `$which` as `$signature`.
macro_rules! title {
    ($which:ident as $($signature:tt)*) => {{
        // SAFETY: a function of this image whose first bytes, or whose call,
        // the installation compared; the signature is the contract's.
        #[allow(unused_unsafe)]
        let function = unsafe { std::mem::transmute::<usize, $($signature)*>(Title::$which.at()) };
        function
    }};
}

/// # Safety
/// `base + offset` is a readable field of type `T`.
unsafe fn field<T: Copy>(base: usize, offset: usize) -> T {
    // SAFETY: the caller's.
    unsafe { ((base + offset) as *const T).read() }
}

type ById = extern "system" fn(u32) -> usize;

/// The title's data have no profile for the notch: without a notch to feel
/// there is no limiter either.
static NO_NOTCH: AtomicBool = AtomicBool::new(false);
/// The pull remembered for the notch, as bits of an `f32`.
static LAST_PULL: AtomicU32 = AtomicU32::new(notch::NONE.to_bits());

/// What one run of the vehicle effects has told so far.
#[derive(Clone, Copy, Default)]
struct Round {
    vehicle: usize,
    profile: u32,
    gate: bool,
}

/// One run of the pedals.
#[derive(Clone, Copy, Default)]
struct Drive {
    state: usize,
    accelerate: f32,
    brake: f32,
    /// The wait as it was before this run.
    since: u32,
    /// The brake of the held speed, put aside while the pedals are worked out.
    aside: Option<f32>,
}

thread_local! {
    // Each is set and read within one call of a title function.
    static ROUND: Cell<Round> = const { Cell::new(Round { vehicle: 0, profile: 0, gate: false }) };
    static DRIVE: Cell<Drive> =
        const { Cell::new(Drive { state: 0, accelerate: 0.0, brake: 0.0, since: 0, aside: None }) };
}

extern "system" fn notch_profile(vehicle: usize, profile: *mut u32, other: *mut u32, simple: u8) {
    title!(NotchProfile as extern "system" fn(usize, *mut u32, *mut u32, u8))(vehicle, profile, other, simple);
    // SAFETY: the title's function has just written it.
    let profile = unsafe { profile.read() };
    ROUND.set(Round { vehicle, profile, gate: false });
}

extern "system" fn notch_gate(player: u32, vehicle: u32, class: u8) -> u32 {
    let answer = title!(NotchGate as extern "system" fn(u32, u32, u8) -> u32)(player, vehicle, class);
    // The answer is the low byte.
    ROUND.set(Round { gate: answer as u8 != 0, ..ROUND.get() });
    answer
}

/// A source with the reference the title took on it.
#[repr(C)]
struct Source {
    references: *const AtomicI32,
    object: usize,
}

/// The title turns off the source it gets here. When the notch is due, it is
/// turned on instead and the title is told there is none.
extern "system" fn notch_source(sources: usize, out: *mut Source, handle: *const u8) -> usize {
    let answer = title!(NotchSource as extern "system" fn(usize, *mut Source, *const u8) -> usize)(sources, out, handle);
    let round = ROUND.take();
    // SAFETY: the title's function has just written it; its caller reads it next.
    let out = unsafe { &mut *out };
    if out.object != 0 && round.gate && orders::speed_limiter() && notch_due(round.vehicle, sources - PLAYER_SOURCES) {
        // SAFETY: a live source, held by the reference in `out`.
        if unsafe { turn_on(out.object, round.profile) } {
            // SAFETY: the count the title's function raised for this
            // reference; its caller no longer gives it back.
            unsafe { &*out.references }.fetch_sub(1, Ordering::SeqCst);
            *out = Source { references: std::ptr::null(), object: 0 };
        }
    }
    answer
}

fn notch_due(vehicle: usize, player: usize) -> bool {
    // SAFETY: the vehicle the title is choosing effects for, and its records
    // by its id, each live or none.
    let facts = unsafe {
        let id: u32 = field(vehicle, VEHICLE_ID);
        let driving = title!(DrivingOf as ById)(id);
        let gears = title!(GearsOf as ById)(id);
        notch::Vehicle {
            class: field(vehicle, VEHICLE_CLASS),
            may: driving == 0 || field::<u8>(driving, DRIVING_MAY) != 0,
            geared: gears != 0 && GEARS.iter().all(|&gear| field::<u16>(gears, gear) != NO_GEAR),
        }
    };
    let mut last = f32::from_bits(LAST_PULL.load(Ordering::Relaxed));
    // SAFETY: the player's controls: the sources lie in them.
    let due = notch::due(facts, &mut last, || unsafe { pull(player, facts.class) });
    LAST_PULL.store(last.to_bits(), Ordering::Relaxed);
    due
}

/// How far the control that accelerates is pulled, -1 to 1, before any curve:
/// read as the title's driving state reads its controls.
///
/// # Safety
/// `player` is the title's live controls of the player.
unsafe fn pull(player: usize, class: u8) -> f32 {
    let index = title!(PullIndex as extern "system" fn(i32) -> i32)(i32::from(class));
    let control = player + PLAYER_CONTROLS + 4 * index as usize;
    let mut record = 0usize;
    // SAFETY: the caller's; the variable is the one the row names.
    unsafe {
        title!(ControlRecord as extern "system" fn(usize, u8, *mut usize, u16, u8))(
            field(player, PLAYER_RECORDS),
            field(player, PLAYER_GENERATION),
            &mut record,
            field(control, 0),
            field(control, 2),
        );
        let input = title!(ControlInput as extern "system" fn(usize) -> usize)(record);
        title!(InputValue as extern "system" fn(usize, u32) -> f32)(input, field(Title::InputFlags.at(), 0))
    }
}

/// Turns the source on with `profile`; `false`: it is left for the title to
/// turn off.
///
/// # Safety
/// `source` is a live effect source of the title.
unsafe fn turn_on(source: usize, profile: u32) -> bool {
    // SAFETY: the caller's; the table's entries are the title's functions.
    let found: usize = unsafe {
        let table: usize = field(source, 0);
        let is_type = std::mem::transmute::<usize, extern "system" fn(usize, u32) -> u8>(field(table, 8 * IS_TYPE));
        if is_type(source, TRIGGER_SOURCE) == 0 {
            return false;
        }
        let use_profile = std::mem::transmute::<usize, extern "system" fn(usize, u32)>(field(table, 8 * USE_PROFILE));
        use_profile(source, profile);
        field(source, SOURCE_PROFILE)
    };
    NO_NOTCH.store(found == 0, Ordering::Relaxed);
    if found == 0 {
        once!(tracing::warn!(
            profile = format_args!("{profile:#010x}"),
            refusal = NO_PROFILE.name(),
            "speed-limiter: the game's data have no such notch; no notch and no limiter"
        ));
        return false;
    }
    once!(tracing::info!(
        profile = format_args!("{profile:#010x}"),
        "speed-limiter: first notch of the right trigger"
    ));
    true
}

extern "system" fn drive(
    state: usize,
    controls: usize,
    accelerate: f32,
    brake: f32,
    gas_out: *mut f32,
    brake_out: *mut f32,
    out: *mut f32,
) {
    // SAFETY: the driving state the title is working on.
    let since = unsafe { field(state, STATE_SINCE) };
    DRIVE.set(Drive { state, accelerate, brake, since, aside: None });
    title!(Drive as extern "system" fn(usize, usize, f32, f32, *mut f32, *mut f32, *mut f32))(
        state, controls, accelerate, brake, gas_out, brake_out, out,
    );
    if let Some(brake) = DRIVE.take().aside {
        // The title's next update may start from it.
        // SAFETY: the controls of this call.
        unsafe { ((controls + CONTROLS_BRAKE) as *mut f32).write(brake) };
    }
}

/// The title has written its time to the state and takes the gas of a held
/// speed from the controls next.
extern "system" fn drive_update(controls: usize) {
    let mut run = DRIVE.get();
    let limited = run.state != 0 && orders::speed_limiter() && !NO_NOTCH.load(Ordering::Relaxed) && {
        // SAFETY: the state `drive` was called with, which is still running;
        // the row `stamp` is the instruction that wrote the time.
        unsafe {
            let since = (run.state + STATE_SINCE) as *mut u32;
            let (limited, keep) = pedals(&run).step(run.since, since.read());
            since.write(keep);
            limited
        }
    };
    if limited {
        title!(SetFlag as extern "system" fn(usize, u32, u8))(controls, HOLD_ROAD_SPEED, 1);
    }
    title!(DriveUpdate as extern "system" fn(usize))(controls);
    if limited {
        let brake = (controls + CONTROLS_BRAKE) as *mut f32;
        // SAFETY: the title's controls. The gas is held, the brake stays the
        // player's: the title takes the stronger of the two.
        run.aside = Some(unsafe { brake.replace(0.0) });
        DRIVE.set(run);
        once!(tracing::info!("speed-limiter: first time the vehicle is held to the speed of the road"));
    }
}

/// # Safety
/// `run.state` is the driving state the title is working on.
unsafe fn pedals(run: &Drive) -> limiter::Pedals {
    // SAFETY: the caller's; the title follows the same pointers in this run.
    unsafe {
        let driving: usize = field(run.state, STATE_DRIVING);
        let vehicle = field::<usize>(driving, DRIVING_VEHICLE) & !0xF;
        let data = title!(VehicleData as ById)(field(vehicle, VEHICLE_ID));
        let blocked = title!(Blocked as extern "system" fn() -> u8)() != 0 && {
            let view = title!(MainView as extern "system" fn() -> usize)();
            title!(IsCurrent as extern "system" fn(usize) -> u8)(view) != 0
        };
        limiter::Pedals {
            accelerate: run.accelerate,
            brake: run.brake,
            may: field::<u8>(driving, DRIVING_MAY) == 1,
            busy: field::<u8>(run.state, STATE_BUSY) != 0,
            exempt: data != 0 && field::<u8>(data, DATA_FLAGS) & DATA_EXEMPT != 0,
            blocked,
        }
    }
}
