//! The hooks between a title made of plain functions and memory.

use std::sync::atomic::AtomicU64;
use std::sync::{Mutex, MutexGuard, PoisonError};

use enginehook_pads::Can;

use super::*;

/// The hooks' statics are one: one test at a time.
static ALONE: Mutex<()> = Mutex::new(());

const ID: u32 = 0x4_0001;
const PROFILE: u32 = 0x4F20_8C92;

/// What the title's functions answer, and what they were told.
static DRIVING: AtomicUsize = AtomicUsize::new(0);
static GEARS_AT: AtomicUsize = AtomicUsize::new(0);
static SOURCE: AtomicUsize = AtomicUsize::new(0);
static COUNT: AtomicI32 = AtomicI32::new(0);
static PULL: AtomicU32 = AtomicU32::new(0);
static FLAGS: AtomicU32 = AtomicU32::new(0x55);
static HAS_PROFILE: AtomicBool = AtomicBool::new(true);
static BLOCKED: AtomicBool = AtomicBool::new(false);
static CURRENT: AtomicBool = AtomicBool::new(true);
static NOW: AtomicU32 = AtomicU32::new(0);
/// The brake the pedals saw, and whether the speed was held.
static SEEN: AtomicU64 = AtomicU64::new(0);

extern "system" fn choose(_: usize, profile: *mut u32, _: *mut u32, _: u8) {
    unsafe { profile.write(PROFILE) }
}
extern "system" fn gate(player: u32, _: u32, _: u8) -> u32 {
    // Only the low byte is the answer.
    0xAB00 | u32::from(player == 0)
}
extern "system" fn source(_: usize, out: *mut Source, _: *const u8) -> usize {
    COUNT.fetch_add(1, Ordering::Relaxed);
    unsafe { out.write(Source { references: &COUNT, object: SOURCE.load(Ordering::Relaxed) }) };
    7
}
extern "system" fn driving(id: u32) -> usize {
    assert_eq!(id, ID);
    DRIVING.load(Ordering::Relaxed)
}
extern "system" fn gears(_: u32) -> usize {
    GEARS_AT.load(Ordering::Relaxed)
}
extern "system" fn data(_: u32) -> usize {
    0
}
extern "system" fn index(class: i32) -> i32 {
    0x100 + class
}
extern "system" fn record(records: usize, generation: u8, out: *mut usize, index: u16, own: u8) {
    assert_eq!((records, generation, index, own), (0x9000, 3, 0x1234, 5));
    unsafe { out.write(0x7777) };
}
extern "system" fn input(record: usize) -> usize {
    record + 1
}
extern "system" fn value(input: usize, flags: u32) -> f32 {
    assert_eq!((input, flags), (0x7778, 0x55));
    f32::from_bits(PULL.load(Ordering::Relaxed))
}
extern "system" fn is_type(_: usize, name: u32) -> u8 {
    u8::from(name == TRIGGER_SOURCE)
}
extern "system" fn use_profile(source: usize, profile: u32) {
    assert_eq!(profile, PROFILE);
    let found = usize::from(HAS_PROFILE.load(Ordering::Relaxed)) * 0x5000;
    unsafe { ((source + SOURCE_PROFILE) as *mut usize).write(found) };
}
extern "system" fn blocked() -> u8 {
    BLOCKED.load(Ordering::Relaxed).into()
}
extern "system" fn view() -> usize {
    0x42
}
extern "system" fn is_current(view: usize) -> u8 {
    assert_eq!(view, 0x42);
    CURRENT.load(Ordering::Relaxed).into()
}
extern "system" fn set_flag(controls: usize, flag: u32, on: u8) {
    assert_eq!((flag, on), (0x20, 1));
    unsafe { (controls as *mut u32).write(1) };
}
/// Works out a gas and a brake for the held speed.
extern "system" fn update(controls: usize) {
    unsafe { ((controls + CONTROLS_BRAKE) as *mut f32).write(0.25) };
}
/// As the title's: the flag off, the wait's time written, the update, the
/// pedals with the stronger brake.
extern "system" fn pedals(state: usize, controls: usize, _: f32, brake: f32, _: *mut f32, out: *mut f32, _: *mut f32) {
    unsafe {
        (controls as *mut u32).write(0);
        ((state + STATE_SINCE) as *mut u32).write(NOW.load(Ordering::Relaxed));
        drive_update(controls);
        out.write(brake.max(field(controls, CONTROLS_BRAKE)));
        let held: u32 = field(controls, 0);
        SEEN.store(u64::from(held) << 32 | u64::from(out.read().to_bits()), Ordering::Relaxed);
    }
}

struct Memory(Vec<u64>);

impl Memory {
    fn new() -> Memory {
        // Room for the low bits the vehicle's pointer loses.
        Memory(vec![0; 0x700])
    }
    fn at(&self) -> usize {
        (self.0.as_ptr() as usize).next_multiple_of(16)
    }
    fn put<T>(&mut self, offset: usize, value: T) {
        unsafe { ((self.at() + offset) as *mut T).write_unaligned(value) }
    }
    fn get<T: Copy>(&self, offset: usize) -> T {
        unsafe { field(self.at(), offset) }
    }
}

struct World {
    _alone: MutexGuard<'static, ()>,
    _table: Box<[usize; 11]>,
    vehicle: Memory,
    driving: Memory,
    gears: Memory,
    _source: Memory,
    player: Memory,
    state: Memory,
    controls: Memory,
}

fn world() -> World {
    let alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    let to: [*const (); TITLE.len()] = [
        choose as _, gate as _, source as _, pedals as _, update as _, set_flag as _, blocked as _, view as _,
        is_current as _, data as _, driving as _, gears as _, index as _, record as _, input as _, value as _,
        (&raw const FLAGS).cast(),
    ];
    for (title, to) in TITLE.iter().zip(to) {
        title.store(to as usize, Ordering::Release);
    }
    let table = Box::new(std::array::from_fn(|entry| match entry {
        IS_TYPE => is_type as *const () as usize,
        USE_PROFILE => use_profile as *const () as usize,
        _ => 0,
    }));
    let [mut vehicle, mut driving, gears, mut source, mut player, mut state, controls] =
        std::array::from_fn(|_| Memory::new());
    vehicle.put(VEHICLE_ID, ID);
    driving.put(DRIVING_MAY, 1u8);
    driving.put(DRIVING_VEHICLE, vehicle.at() | 5);
    source.put(0, table.as_ptr() as usize);
    player.put(PLAYER_RECORDS, 0x9000usize);
    player.put(PLAYER_GENERATION, 3u8);
    player.put(PLAYER_CONTROLS + 4 * 0x100, 0x1234u16);
    player.put(PLAYER_CONTROLS + 4 * 0x100 + 2, 5u8);
    state.put(STATE_DRIVING, driving.at());
    for (to, memory) in [(&DRIVING, &driving), (&GEARS_AT, &gears), (&SOURCE, &source)] {
        to.store(memory.at(), Ordering::Relaxed);
    }
    for (answer, value) in [(&HAS_PROFILE, true), (&BLOCKED, false), (&CURRENT, true), (&NO_NOTCH, false)] {
        answer.store(value, Ordering::Relaxed);
    }
    COUNT.store(0, Ordering::Relaxed);
    LAST_PULL.store(notch::NONE.to_bits(), Ordering::Relaxed);
    orders::in_use(Some(Can { trigger_effects: true, ..Can::default() }));
    World { _alone: alone, _table: table, vehicle, driving, gears, _source: source, player, state, controls }
}

impl World {
    /// The title's routine of a frame: whether it is left a source to turn off.
    fn effects(&self, player: u32) -> bool {
        let (mut profile, mut other) = (0, 0);
        notch_profile(self.vehicle.at(), &mut profile, &mut other, 1);
        assert_eq!(notch_gate(player, ID, 0) >> 8, 0xAB, "the answer goes on whole");
        let mut out = Source { references: std::ptr::null(), object: 1 };
        assert_eq!(notch_source(self.player.at() + PLAYER_SOURCES, &mut out, std::ptr::null()), 7);
        // The title gives back the reference it was left with.
        let left = out.object != 0;
        COUNT.fetch_sub(i32::from(left), Ordering::Relaxed);
        assert_eq!(COUNT.load(Ordering::Relaxed), 0, "each reference is given back once");
        left
    }

    /// The pedals at `now`: whether the speed is held, the brake they give.
    fn drive(&self, accelerate: f32, brake: f32, now: u32) -> (bool, f32) {
        NOW.store(now, Ordering::Relaxed);
        let (mut gas, mut out, mut last) = (0.0, 0.0, 0.0);
        drive(self.state.at(), self.controls.at(), accelerate, brake, &mut gas, &mut out, &mut last);
        assert_eq!(self.controls.get::<f32>(CONTROLS_BRAKE), 0.25, "the title finds its own brake again");
        let seen = SEEN.load(Ordering::Relaxed);
        (seen >> 32 != 0, f32::from_bits(seen as u32))
    }
}

#[test]
fn the_notch_is_turned_on_in_place_of_off_where_it_is_due() {
    let mut world = world();
    PULL.store(0.5f32.to_bits(), Ordering::Relaxed);
    assert!(!world.effects(0), "a gear is in");
    assert!(world.effects(1), "the title's own gate");
    world.gears.put(GEARS[0], NO_GEAR);
    assert!(!world.effects(0), "between gears, the trigger is still");
    PULL.store(0.8f32.to_bits(), Ordering::Relaxed);
    assert!(world.effects(0));
    world.gears.put(GEARS[0], 0u16);
    world.driving.put(DRIVING_MAY, 0u8);
    assert!(world.effects(0));
    world.driving.put(DRIVING_MAY, 1u8);
    assert!(!world.effects(0));
    orders::in_use(Some(Can { light: true, ..Can::default() }));
    assert!(world.effects(0), "a pad whose triggers cannot push back");
    orders::in_use(None);
    assert!(world.effects(0), "keyboard and mouse");
}

#[test]
fn the_speed_is_held_below_the_notch_and_the_brake_stays_the_players() {
    let mut world = world();
    assert_eq!(world.drive(0.5, 0.0, 5000), (true, 0.0));
    assert_eq!(world.state.get::<u32>(STATE_SINCE), 0);
    assert_eq!(world.drive(1.0, 0.0, 5010), (false, 0.25), "the title's own pedals");
    assert_eq!(world.drive(0.5, 0.0, 6000), (false, 0.25));
    assert_eq!(world.state.get::<u32>(STATE_SINCE), 5010, "the wait runs on");
    assert_eq!(world.drive(0.5, 0.0, 6760), (true, 0.0));
    BLOCKED.store(true, Ordering::Relaxed);
    assert!(!world.drive(0.5, 0.0, 6770).0);
    CURRENT.store(false, Ordering::Relaxed);
    world.state.put(STATE_SINCE, 0u32);
    assert!(world.drive(0.5, 0.0, 6780).0, "the mode holds it back in one view only");
    orders::in_use(None);
    assert_eq!(world.drive(0.5, 0.0, 6790), (false, 0.25));
    assert_eq!(world.state.get::<u32>(STATE_SINCE), 6790, "as the title left it");
}

#[test]
fn without_the_profile_there_is_neither_notch_nor_limiter() {
    let world = world();
    HAS_PROFILE.store(false, Ordering::Relaxed);
    assert!(world.effects(0), "the title turns the source off");
    assert!(!world.drive(0.5, 0.0, 5000).0);
    HAS_PROFILE.store(true, Ordering::Relaxed);
    assert!(!world.effects(0));
    assert!(world.drive(0.5, 0.0, 9000).0);
}
