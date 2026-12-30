//! DualSense haptics through the title's `PadHaptics` mixer group.
//!
//! The title's per-group mixer output step runs once for every live group on
//! its mixer thread. A small trampoline checks whether the group is
//! `PadHaptics` and copies its stereo channels (the game's haptic sounds, the
//! PS5 build's actuator submix) into a ring. A worker opens the DualSense's
//! 4-channel USB audio endpoint ("Speakers (DualSense Wireless Controller)")
//! through WASAPI shared mode and plays that ring on channels 3 and 4, the
//! voice-coil actuators; channels 1 and 2 are the pad speaker.
//!
//! The pad speaker is off by default. With `ENGINEHOOK_DS_SPEAKER=1` the
//! player also creates the title's `Pad` mixer group (route 6), redirects the
//! sounds the title would send to the TV there, and plays that group on
//! channels 1 and 2. `ENGINEHOOK_DS_SPEAKER=police` sends only the police
//! radio to the speaker (Tequila v1.0.0's `LARP_DS_SPEAKER=police`); the phone
//! and menus stay on the main output. `ENGINEHOOK_DS_POLICE_RADIO=0` keeps the
//! radio on the main output even with the speaker enabled. The radio route is
//! rebuilt by restarting its sound when the speaker becomes live or stops.
//!
//! While that stream is live, `enginehook-pads` clears the rumble-emulation
//! bits of the pad's output reports, so the pad's ordinary haptic vibration
//! does not fight the audio. The title's two grip motor levels are instead
//! mixed into this stream as a low hum, like the console feel. Trigger effects
//! and the light bar keep going through the normal report.
//!
//! Over Bluetooth Windows shows no audio endpoint: the same two streams go to
//! the pad in HID reports ([`bluetooth`]). A cable comes first. With neither,
//! ordinary rumble works as before. Settings (environment, with a `LARP_*`
//! fallback for Tequila-compatible setups):
//! - `ENGINEHOOK_DS_BLUETOOTH`: `off` leaves a Bluetooth pad to ordinary rumble.
//! - `ENGINEHOOK_DS_BT_SPEAKER`: `off` keeps its speaker silent while
//!   `ENGINEHOOK_DS_SPEAKER` is on for the cable.
//! - `ENGINEHOOK_DS_HAPTICS`: `auto` (default), `on`, `off`.
//! - `ENGINEHOOK_HAPTICS_GAIN_DB`: actuator gain in dB, default `+8`, or `-6`
//!   when PS5 feel has patched the title's PadHaptics gain to `+20` (net
//!   `+14 dB`, the title's PC-with-PS5-controller level); clamped to
//!   `-24..=24`.
//! - `ENGINEHOOK_DS_SPEAKER`: `off` (default), `1`/`on`, or `police` (the
//!   police radio alone goes to the speaker; other pad sounds stay on the TV).
//! - `ENGINEHOOK_DS_POLICE_RADIO`: `off` keeps the police radio on the main
//!   output; `auto`/`on` (default) lets it go to the speaker when live.
//! - `ENGINEHOOK_DS_SPEAKER_GAIN_DB`: speaker gain in dB, default `0`.
//! - `ENGINEHOOK_HAPTICS_LOG`: `1` logs the first captured group and levels.
//!
//! The haptic channels pass through the 1300 Hz Kaiser low-pass from
//! Tequila's `band.rs` before the motor hum is added, so sound above 1.5 kHz
//! does not fold back into a buzz when the actuators take every 16th sample.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

mod band;
mod bluetooth;
use band::Band;

const OUTPUT_STEP: usize = 0x4e5_9960;
const OUTPUT_PROLOGUE: [u8; 17] = [
    // push rsi; push rdi; push rbx; sub rsp, 0xa0; mov rsi, [rcx+0x7b0]
    0x56, 0x57, 0x53, 0x48, 0x81, 0xec, 0xa0, 0x00, 0x00, 0x00, 0x48, 0x8b, 0xb1, 0xb0, 0x07, 0x00, 0x00,
];
const MANAGER: usize = 0xa92_4088;
const PAD_HAPTICS_ID: usize = 0xaa3_6944;
const GROUP_COUNT: usize = 0x14;
const GROUPS: usize = 0x18;
const GROUP_SIZE: usize = 0x820;
const GROUP_BUFFERS: usize = 0x670;
const GROUP_CHANNELS: usize = 0x7d0;
const GROUP_OUTPUT: usize = 0x7b0;
const GROUP_SENDS: usize = 0x7cc;
const GROUP_CAPACITY: usize = 0x10;
const REGISTERED: usize = 0x1240;
const REGISTERED_COUNT: usize = 0x12d0;
const REGISTERED_MAX: i32 = ((REGISTERED_COUNT - REGISTERED) / 8) as i32;
const PAD_CHANNELS: u32 = 2;
const NO_GROUP: u32 = u32::MAX;

const PAD_HAPTICS_TAIL: usize = 0x5cb_302b;
const PAD_HAPTICS_TAIL_BYTES: [u8; 5] = [0xe9, 0x70, 0x8a, 0xc4, 0xff];
const REGISTER_GROUP: usize = 0x58f_baa0;
const REGISTER_GROUP_PROLOGUE: [u8; 7] = [0x48, 0x63, 0x81, 0xd0, 0x12, 0x00, 0x00];
const CREATE_GROUP: usize = 0x180_e380;
const CREATE_GROUP_PROLOGUE: [u8; 12] = [
    0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x38,
];
const ROUTE_TABLE: usize = 0x674_f470;
const ROUTE_FIRST: usize = 2;
const ROUTE_SPEAKER: usize = 6;
const ROUTE_NONE_TARGET: usize = 0x4de_7317;
const ROUTE_HAPTICS_TARGET: usize = 0x4de_7344;
const ROUTE_REWRITE: usize = 0x4de_69cf;
const ROUTE_REWRITE_BYTES: [u8; 10] = [0xbf, 0x02, 0x00, 0x00, 0x00, 0xe9, 0xdf, 0xfd, 0xff, 0xff];
const ROUTE_REWRITE_NEXT: usize = 0x4de_67b8;
const ROUTE6_BRANCH: usize = 0x4de_6bc0;
const ROUTE6_BRANCH_BYTES: [u8; 6] = [0x0f, 0x84, 0xf6, 0x03, 0x00, 0x00];
const ROUTE6_CASE: usize = 0x4de_6fbc;
const SEND: usize = 0x4de_7800;
const SEND_PROLOGUE: [u8; 9] = [0x48, 0x83, 0xec, 0x48, 0x83, 0xf9, 0xff, 0x74, 0x43];
const RADIO_GROUP_STORE: usize = 0xb9_a3bd;
const RADIO_GROUP_STORE_BYTES: [u8; 9] = [0x66, 0x41, 0x89, 0x84, 0x24, 0x82, 0x03, 0x00, 0x00];
const RADIO_GROUP_STORE_NEXT: usize = RADIO_GROUP_STORE + RADIO_GROUP_STORE_BYTES.len();
const RADIO_ROUTE_STORE: [u8; 9] = [0x41, 0xc6, 0x84, 0x24, 0x94, 0x03, 0x00, 0x00, 0x06];
const RADIO_ALONE: u8 = 0x7e;
const ROUTE_CHOICE: usize = 0x4de_6bbd;
const ROUTE_CHOICE_BYTES: [u8; 9] = [0x83, 0xfd, 0x06, 0x0f, 0x84, 0xf6, 0x03, 0x00, 0x00];
const ROUTE_CHOICE_NEXT: usize = ROUTE_CHOICE + ROUTE_CHOICE_BYTES.len();
const DRY_ROUTE: usize = 0x148_1833;
const DRY_ROUTE_BYTES: [u8; 7] = [0x80, 0xbd, 0xfe, 0x08, 0x00, 0x00, 0x06];
const RADIO_UPDATE: usize = 0xb9_9f80;
const RADIO_UPDATE_PROLOGUE: [u8; 19] = [
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x81, 0xec, 0x08,
    0x04, 0x00, 0x00,
];
const RADIO_SOUND_B: usize = 0x18;
const SOUND_OF_HANDLE: usize = 0x4da_31b0;
const SOUND_OF_HANDLE_PROLOGUE: [u8; 5] = [0x44, 0x0f, 0xb6, 0x41, 0x06];
const SOUND_STOP: usize = 0x95_19a0;
const SOUND_STOP_PROLOGUE: [u8; 6] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53];
const SOUND_STOP_HASH: u32 = 0x7585_d45d;
const RADIO_SEEN_MAX: usize = 64;

/// One mixer block's frames per channel.
const FRAME: usize = 256;
/// The controller endpoints run at this rate.
const RATE: u32 = 48_000;
const RING: usize = 4096;
const BACKLOG: usize = 2048;
const DEFAULT_GAIN_DB: f32 = 8.0;
/// When PS5 feel patches `Haptics_PS5_Gain` to +20 dB, -6 dB brings the mix
/// to +14 dB, the PC-with-PS5-controller level (Tequila v1.0.0).
const PS5_GAIN_DEFAULT_DB: f32 = -6.0;
const GAIN_DB_RANGE: std::ops::RangeInclusive<f32> = -24.0..=24.0;

static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static IMAGE: AtomicUsize = AtomicUsize::new(0);
static HOOKED: AtomicBool = AtomicBool::new(false);
static ACTIVE: AtomicBool = AtomicBool::new(false);
static PLAYER_STARTED: AtomicBool = AtomicBool::new(false);
static STOPPING: AtomicBool = AtomicBool::new(false);
static DESCRIBED: AtomicBool = AtomicBool::new(false);
static PAD_DESCRIBED: AtomicBool = AtomicBool::new(false);
static GAIN: AtomicU32 = AtomicU32::new(0);
static SPEAKER_GAIN: AtomicU32 = AtomicU32::new(0);
static LOG: AtomicBool = AtomicBool::new(false);

static PAD_GROUP: AtomicUsize = AtomicUsize::new(0);
static PAD_MANAGER: AtomicUsize = AtomicUsize::new(0);
/// Index of the title's `Pad` speaker group, or `u32::MAX`.
static PAD_ROUTE: AtomicU32 = AtomicU32::new(NO_GROUP);
static ROUTE_SLOT: AtomicUsize = AtomicUsize::new(0);
static SPEAKER: AtomicBool = AtomicBool::new(false);
static PLAYING: AtomicBool = AtomicBool::new(false);
static ONLY_RADIO: AtomicBool = AtomicBool::new(false);
static RADIO: AtomicBool = AtomicBool::new(true);
static RADIO_SLOT: AtomicUsize = AtomicUsize::new(0);
static RADIO_GEN: AtomicU32 = AtomicU32::new(0);
static RADIO_WAS_ON: AtomicBool = AtomicBool::new(false);
static ROUTED: AtomicU32 = AtomicU32::new(0);
static RADIO_SEEN: Mutex<Vec<(usize, u32)>> = Mutex::new(Vec::new());
static RADIO_ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static RADIO_BASE: AtomicUsize = AtomicUsize::new(0);

static RING_STATE: Mutex<Option<Ring>> = Mutex::new(None);
static SPEAKER_RING: Mutex<Option<Ring>> = Mutex::new(None);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HapticsSetting {
    Off,
    Auto,
    On,
}

fn parse_setting(raw: Option<&str>) -> HapticsSetting {
    let Some(value) = raw.map(str::trim) else {
        return HapticsSetting::Auto;
    };
    if value.is_empty() {
        return HapticsSetting::Auto;
    }
    if value == "0"
        || value.eq_ignore_ascii_case("off")
        || value.eq_ignore_ascii_case("false")
        || value.eq_ignore_ascii_case("no")
    {
        HapticsSetting::Off
    } else if value == "1"
        || value.eq_ignore_ascii_case("on")
        || value.eq_ignore_ascii_case("true")
        || value.eq_ignore_ascii_case("yes")
    {
        HapticsSetting::On
    } else {
        HapticsSetting::Auto
    }
}

fn env_first(keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| std::env::var(key).ok())
}

fn parse_gain_db(raw: Option<&str>, default_db: f32) -> f32 {
    raw.and_then(|text| text.trim().parse::<f32>().ok())
        .filter(|db| db.is_finite())
        .map(|db| db.clamp(*GAIN_DB_RANGE.start(), *GAIN_DB_RANGE.end()))
        .unwrap_or(default_db)
}

#[cfg(test)]
fn gain_from_text(raw: Option<&str>, default_db: f32) -> f32 {
    linear_gain(parse_gain_db(raw, default_db))
}

fn env_flag(keys: &[&str]) -> bool {
    env_first(keys).is_some_and(|value| {
        let value = value.trim();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes") || value.eq_ignore_ascii_case("on")
    })
}

/// Copies stereo frames from the mixer thread to the player thread.
struct Ring {
    data: Box<[[f32; 2]]>,
    start: usize,
    len: usize,
    frames: u64,
    dropped: u64,
    peak: f32,
}

impl Ring {
    fn new(capacity: usize) -> Self {
        Self { data: vec![[0.0; 2]; capacity].into_boxed_slice(), start: 0, len: 0, frames: 0, dropped: 0, peak: 0.0 }
    }

    fn push(&mut self, left: &[f32], right: &[f32]) {
        let cap = self.data.len();
        for (&l, &r) in left.iter().zip(right) {
            if self.len == cap {
                self.start = (self.start + 1) % cap;
                self.len -= 1;
                self.dropped += 1;
            }
            self.data[(self.start + self.len) % cap] = [l, r];
            self.len += 1;
            self.peak = self.peak.max(l.abs()).max(r.abs());
        }
        self.frames += 1;
    }

    fn pop_into(&mut self, out: &mut [[f32; 2]]) -> usize {
        let n = out.len().min(self.len);
        let cap = self.data.len();
        for (i, frame) in out.iter_mut().take(n).enumerate() {
            *frame = self.data[(self.start + i) % cap];
        }
        self.start = (self.start + n) % cap;
        self.len -= n;
        n
    }

    fn trim(&mut self, max: usize) {
        if self.len > max {
            let drop = self.len - max;
            self.start = (self.start + drop) % self.data.len();
            self.len = max;
            self.dropped += drop as u64;
        }
    }

    fn clear(&mut self) {
        self.start = 0;
        self.len = 0;
    }
}

/// The game ends, or the player was told to stop.
fn stopping() -> bool {
    STOPPING.load(Ordering::Acquire) || enginehook_pads::haptics::ended()
}

fn lock_ring() -> std::sync::MutexGuard<'static, Option<Ring>> {
    RING_STATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn lock_speaker() -> std::sync::MutexGuard<'static, Option<Ring>> {
    SPEAKER_RING.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

unsafe fn pad_haptics_group(base: usize) -> Option<usize> {
    // SAFETY: title globals and group table, alive while its mixer runs.
    unsafe {
        let manager = std::ptr::read_volatile((base + MANAGER) as *const usize);
        if manager == 0 {
            return None;
        }
        let id = std::ptr::read_volatile((base + PAD_HAPTICS_ID) as *const u16);
        let count = std::ptr::read_volatile((manager + GROUP_COUNT) as *const u32);
        let groups = std::ptr::read_volatile((manager + GROUPS) as *const usize);
        (id != 0xffff && u32::from(id) < count && groups != 0).then(|| groups + usize::from(id) * GROUP_SIZE)
    }
}

unsafe extern "system" fn output_step(group: usize) -> usize {
    if ACTIVE.load(Ordering::Relaxed) {
        let base = IMAGE.load(Ordering::Relaxed);
        // SAFETY: title mixer calls this for a live group during boot/play.
        let ours = unsafe { pad_haptics_group(base) == Some(group) };
        if ours {
            // SAFETY: fields of the title's group, its buffers hold FRAME floats.
            unsafe {
                let channels = std::ptr::read_volatile((group + GROUP_CHANNELS) as *const u32) as usize;
                let buffers = (group + GROUP_BUFFERS) as *const *const f32;
                if LOG.load(Ordering::Relaxed) && !DESCRIBED.swap(true, Ordering::Relaxed) {
                    let output = std::ptr::read_volatile((group + GROUP_OUTPUT) as *const usize);
                    let sends = std::ptr::read_volatile((group + GROUP_SENDS) as *const u32);
                    tracing::info!(
                        group = format_args!("{group:#x}"),
                        channels,
                        output = format_args!("{output:#x}"),
                        sends,
                        "haptics: first PadHaptics frame"
                    );
                }
                if channels > 0 {
                    let left = *buffers;
                    let right = if channels >= 2 { *buffers.add(1) } else { left };
                    if !left.is_null() && !right.is_null() {
                        let left = std::slice::from_raw_parts(left, FRAME);
                        let right = std::slice::from_raw_parts(right, FRAME);
                        if let Some(ring) = lock_ring().as_mut() {
                            ring.push(left, right);
                        }
                    }
                }
            }
        } else if SPEAKER.load(Ordering::Relaxed) && group != 0 && PAD_GROUP.load(Ordering::Acquire) == group {
            // SAFETY: the title's Pad speaker group, during its output step.
            unsafe { take_speaker(group) }
        }
    }
    let original = ORIGINAL.load(Ordering::Relaxed);
    // SAFETY: our trampoline runs the displaced prologue and returns to the title.
    unsafe { std::mem::transmute::<usize, unsafe extern "system" fn(usize) -> usize>(original)(group) }
}

/// Copies the Pad speaker group's mono/stereo frame into its ring.
///
/// # Safety
/// `group` is the title's `Pad` group during its output step.
unsafe fn take_speaker(group: usize) {
    // SAFETY: fields of the title's group, its buffers hold FRAME floats.
    unsafe {
        if LOG.load(Ordering::Relaxed) && !PAD_DESCRIBED.swap(true, Ordering::Relaxed) {
            let channels = std::ptr::read_volatile((group + GROUP_CHANNELS) as *const u32);
            tracing::info!(group = format_args!("{group:#x}"), channels, "haptics: first Pad (speaker) frame");
        }
        if let Some(ring) = lock_speaker().as_mut() {
            let channels = std::ptr::read_volatile((group + GROUP_CHANNELS) as *const u32);
            if channels == 0 {
                return;
            }
            let first = std::ptr::read_volatile((group + GROUP_BUFFERS) as *const *const f32);
            if first.is_null() {
                return;
            }
            let mono = std::slice::from_raw_parts(first, FRAME);
            ring.push(mono, mono);
        }
    }
}

type CreateGroup = unsafe extern "system" fn(usize, *const u8, u32, u8, u8, i32) -> usize;
type RegisterGroup = unsafe extern "system" fn(usize, usize) -> usize;

unsafe extern "system" fn after_pad_haptics(manager: usize, group: usize) -> usize {
    let base = IMAGE.load(Ordering::Relaxed);
    // SAFETY: title functions at their verified offsets.
    unsafe {
        let register: RegisterGroup = std::mem::transmute(base + REGISTER_GROUP);
        let create: CreateGroup = std::mem::transmute(base + CREATE_GROUP);
        let result = register(manager, group);
        make_pad_group(manager, create, register);
        result
    }
}

/// Creates and registers the `Pad` group (route 6) beside `PadHaptics`.
///
/// # Safety
/// Runs on the title's mixer thread with a live group manager.
unsafe fn make_pad_group(manager: usize, create: CreateGroup, register: RegisterGroup) {
    if manager == 0 || PAD_MANAGER.swap(manager, Ordering::AcqRel) == manager {
        return;
    }
    // SAFETY: manager fields are live while the title's mixer runs.
    unsafe {
        let capacity = std::ptr::read_volatile((manager + GROUP_CAPACITY) as *const u32);
        let count = std::ptr::read_volatile((manager + GROUP_COUNT) as *const u32);
        let registered = std::ptr::read_volatile((manager + REGISTERED_COUNT) as *const i32);
        if count >= capacity || !(0..REGISTERED_MAX).contains(&registered) {
            tracing::warn!(
                count,
                capacity,
                registered,
                "haptics: no room for the Pad group; the pad speaker's sounds stay on the TV"
            );
            return;
        }
        let group = create(manager, c"Pad".as_ptr().cast(), PAD_CHANNELS, 1, 0, -1);
        let groups = std::ptr::read_volatile((manager + GROUPS) as *const usize);
        if group == 0 || groups == 0 || group < groups || !(group - groups).is_multiple_of(GROUP_SIZE) {
            tracing::warn!("haptics: the title did not make the Pad group");
            return;
        }
        register(manager, group);
        let Ok(id) = u32::try_from((group - groups) / GROUP_SIZE) else {
            return;
        };
        PAD_ROUTE.store(id, Ordering::Release);
        PAD_GROUP.store(group, Ordering::Release);
        refresh_route_six();
        tracing::info!(
            id,
            channels = PAD_CHANNELS,
            group = format_args!("{group:#x}"),
            "haptics: made the Pad group (route 6, the pad speaker's sounds)"
        );
    }
}

fn speaker_enabled(text: Option<&str>) -> bool {
    parse_setting(text) == HapticsSetting::On
}

fn only_police_radio(text: Option<&str>) -> bool {
    text.is_some_and(|text| text.trim().eq_ignore_ascii_case("police"))
}

fn speaker_live() -> bool {
    ACTIVE.load(Ordering::Relaxed)
        && PLAYING.load(Ordering::Acquire)
        && SPEAKER.load(Ordering::Relaxed)
        && PAD_GROUP.load(Ordering::Acquire) != 0
        && PAD_ROUTE.load(Ordering::Acquire) != NO_GROUP
}

fn route_six() -> u32 {
    if speaker_live() && !ONLY_RADIO.load(Ordering::Relaxed) { 6 } else { 2 }
}

fn radio_on() -> bool {
    RADIO.load(Ordering::Relaxed) && speaker_live()
}

fn refresh_route_six() {
    let slot = ROUTE_SLOT.load(Ordering::Acquire);
    if slot != 0 {
        // SAFETY: slot is the writable near data allocated for this atomic.
        unsafe { (*(slot as *const AtomicU32)).store(route_six(), Ordering::Relaxed) };
    }
    let slot = RADIO_SLOT.load(Ordering::Acquire);
    if slot != 0 {
        // SAFETY: as above, for the police-radio flag.
        unsafe { (*(slot as *const AtomicU32)).store(u32::from(radio_on()), Ordering::Relaxed) };
    }
    let on = radio_on();
    if RADIO_WAS_ON.swap(on, Ordering::Relaxed) != on {
        RADIO_GEN.fetch_add(1, Ordering::Relaxed);
    }
}

fn set_playing(playing: bool) {
    PLAYING.store(playing, Ordering::Release);
    refresh_route_six();
}

extern "system" fn speaker_route(_engine: usize, _route: u32, _flag: u32) -> i32 {
    if speaker_live() {
        ROUTED.fetch_add(1, Ordering::Relaxed);
        PAD_ROUTE.load(Ordering::Acquire) as i32
    } else {
        0
    }
}

fn radio_needs_restart(seen: &mut Vec<(usize, u32)>, emitter: usize, generation: u32) -> bool {
    if generation == 0 {
        return false;
    }
    if let Some(entry) = seen.iter_mut().find(|(e, _)| *e == emitter) {
        if entry.1 == generation {
            return false;
        }
        entry.1 = generation;
        return true;
    }
    if seen.len() >= RADIO_SEEN_MAX {
        seen.remove(0);
    }
    seen.push((emitter, generation));
    true
}

extern "system" fn radio_update(emitter: usize, a: usize, b: usize, c: usize) -> usize {
    let generation = RADIO_GEN.load(Ordering::Relaxed);
    let restart = emitter != 0
        && radio_needs_restart(
            &mut RADIO_SEEN.lock().unwrap_or_else(std::sync::PoisonError::into_inner),
            emitter,
            generation,
        );
    let base = RADIO_BASE.load(Ordering::Acquire);
    if restart && base != 0 {
        // SAFETY: title functions at their verified offsets.
        unsafe {
            let sound_of: extern "system" fn(usize) -> usize = std::mem::transmute(base + SOUND_OF_HANDLE);
            let stop: extern "system" fn(usize, u8, u32) = std::mem::transmute(base + SOUND_STOP);
            let sound = sound_of(emitter + RADIO_SOUND_B);
            if sound != 0 {
                stop(sound, 1, SOUND_STOP_HASH);
                tracing::info!(emitter = format_args!("{emitter:#x}"), "haptics: police radio restarted on its new route");
            }
        }
    }
    // SAFETY: trampoline installed by detour before RADIO_UPDATE was redirected.
    let original: unsafe extern "system" fn(usize, usize, usize, usize) -> usize =
        unsafe { std::mem::transmute(RADIO_ORIGINAL.load(Ordering::Acquire)) };
    // SAFETY: same arguments and calling convention as the title's function.
    unsafe { original(emitter, a, b, c) }
}

fn absolute_jump(to: usize) -> [u8; 14] {
    let mut j = [0xff, 0x25, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    j[6..].copy_from_slice(&(to as u64).to_le_bytes());
    j
}

fn radio_stub(at: usize, flag: usize, back: usize, route: u8) -> Option<[u8; 44]> {
    let disp = i32::try_from(flag as i64 - (at + 19) as i64).ok()?;
    let mut c = [0u8; 44];
    c[0..9].copy_from_slice(&RADIO_GROUP_STORE_BYTES);
    c[9..11].copy_from_slice(&[0xf7, 0x05]);
    c[11..15].copy_from_slice(&disp.to_le_bytes());
    c[15..19].copy_from_slice(&1u32.to_le_bytes());
    c[19..21].copy_from_slice(&[0x74, 30 - 21]);
    c[21..30].copy_from_slice(&RADIO_ROUTE_STORE);
    c[29] = route;
    c[30..32].copy_from_slice(&[0xff, 0x25]);
    c[36..44].copy_from_slice(&(back as u64).to_le_bytes());
    Some(c)
}

const SELECTOR_SIX_LEN: usize = 94;

fn selector_six(route: usize, send: usize, case: usize) -> [u8; SELECTOR_SIX_LEN] {
    let mut c = [0u8; SELECTOR_SIX_LEN];
    c[0..7].copy_from_slice(&[0x50, 0x51, 0x52, 0x41, 0x50, 0x41, 0x51]);
    c[7..11].copy_from_slice(&[0x48, 0x83, 0xec, 0x48]);
    c[11..17].copy_from_slice(&[0xc5, 0xf8, 0x11, 0x44, 0x24, 0x20]);
    c[17..23].copy_from_slice(&[0xc5, 0xf8, 0x11, 0x4c, 0x24, 0x30]);
    c[23..25].copy_from_slice(&[0x48, 0xb8]);
    c[25..33].copy_from_slice(&(route as u64).to_le_bytes());
    c[33..35].copy_from_slice(&[0x8b, 0x08]);
    c[35..39].copy_from_slice(&[0xc5, 0xca, 0x58, 0xce]);
    c[39..42].copy_from_slice(&[0x49, 0x89, 0xf8]);
    c[42..45].copy_from_slice(&[0x45, 0x31, 0xc9]);
    c[45..47].copy_from_slice(&[0x48, 0xb8]);
    c[47..55].copy_from_slice(&(send as u64).to_le_bytes());
    c[55..57].copy_from_slice(&[0xff, 0xd0]);
    c[57..63].copy_from_slice(&[0xc5, 0xf8, 0x10, 0x44, 0x24, 0x20]);
    c[63..69].copy_from_slice(&[0xc5, 0xf8, 0x10, 0x4c, 0x24, 0x30]);
    c[69..73].copy_from_slice(&[0x48, 0x83, 0xc4, 0x48]);
    c[73..80].copy_from_slice(&[0x41, 0x59, 0x41, 0x58, 0x5a, 0x59, 0x58]);
    c[80..86].copy_from_slice(&[0xff, 0x25, 0x00, 0x00, 0x00, 0x00]);
    c[86..94].copy_from_slice(&(case as u64).to_le_bytes());
    c
}

const ROUTE_CHOOSER_LEN: usize = 55;

fn route_chooser(at: usize, flag: usize, selector: usize, on: usize, case: usize) -> Option<[u8; ROUTE_CHOOSER_LEN]> {
    let near = |from: usize, to: usize| i32::try_from(to as i64 - from as i64).ok();
    let mut c = [0u8; ROUTE_CHOOSER_LEN];
    c[0..5].copy_from_slice(&[0x83, 0xfd, 0x06, 0x74, 41 - 5]);
    c[5..10].copy_from_slice(&[0x83, 0xfd, RADIO_ALONE, 0x75, 27 - 10]);
    c[10..12].copy_from_slice(&[0xf7, 0x05]);
    c[12..16].copy_from_slice(&near(at + 20, flag)?.to_le_bytes());
    c[16..20].copy_from_slice(&1u32.to_le_bytes());
    c[20..22].copy_from_slice(&[0x74, 27 - 22]);
    c[22] = 0xe9;
    c[23..27].copy_from_slice(&near(at + 27, selector)?.to_le_bytes());
    c[27..41].copy_from_slice(&absolute_jump(on));
    c[41..55].copy_from_slice(&absolute_jump(case));
    Some(c)
}

const DRY_CHOOSER_LEN: usize = 30;

fn dry_chooser(back: usize) -> [u8; DRY_CHOOSER_LEN] {
    let mut c = [0u8; DRY_CHOOSER_LEN];
    c[0..7].copy_from_slice(&DRY_ROUTE_BYTES);
    c[7..9].copy_from_slice(&[0x74, 16 - 9]);
    c[9..16].copy_from_slice(&DRY_ROUTE_BYTES);
    c[15] = RADIO_ALONE;
    c[16..30].copy_from_slice(&absolute_jump(back));
    c
}

fn branch_to(at: usize, target: usize) -> Option<[u8; 6]> {
    let rel = i32::try_from(target as i64 - (at + ROUTE6_BRANCH_BYTES.len()) as i64).ok()?;
    let mut je = [0x0f, 0x84, 0, 0, 0, 0];
    je[2..].copy_from_slice(&rel.to_le_bytes());
    Some(je)
}

fn linear_gain(db: f32) -> f32 {
    10f32.powf(db.clamp(*GAIN_DB_RANGE.start(), *GAIN_DB_RANGE.end()) / 20.0)
}

fn set_gain_db(db: f32) {
    if db.is_finite() {
        GAIN.store(linear_gain(db).to_bits(), Ordering::Relaxed);
    }
}

fn set_speaker_gain_db(db: f32) {
    if db.is_finite() {
        SPEAKER_GAIN.store(linear_gain(db).to_bits(), Ordering::Relaxed);
    }
}

fn gain() -> f32 {
    f32::from_bits(GAIN.load(Ordering::Relaxed))
}

#[derive(Default)]
struct Hum {
    t: u32,
}

impl Hum {
    const HEAVY_HZ: f32 = 60.0;
    const LIGHT_HZ: f32 = 160.0;
    const LEVEL: f32 = 0.5;

    fn add(&mut self, frames: &mut [[f32; 2]], (heavy, light): (f32, f32), scale: f32) {
        if heavy == 0.0 && light == 0.0 {
            self.t = 0;
            return;
        }
        let step = std::f32::consts::TAU / RATE as f32;
        for frame in frames {
            let t = self.t as f32 * step;
            frame[0] += heavy * Self::LEVEL * scale * (Self::HEAVY_HZ * t).sin();
            frame[1] += light * Self::LEVEL * scale * (Self::LIGHT_HZ * t).sin();
            self.t = (self.t + 1) % (RATE / 20);
        }
    }
}

/// Interleaves stereo haptic frames into the controller's 4-channel buffer:
/// speaker frames on channels 1 and 2, actuator frames on channels 3 and 4.
fn interleave(
    haptics: &[[f32; 2]],
    speaker: &[[f32; 2]],
    gain: f32,
    speaker_gain: f32,
    channels: usize,
    out: &mut [f32],
) {
    out.fill(0.0);
    if channels < 4 {
        return;
    }
    for (i, frame) in out.chunks_exact_mut(channels).enumerate() {
        if let Some(s) = speaker.get(i) {
            frame[0] = (s[0] * speaker_gain).clamp(-1.0, 1.0);
            frame[1] = (s[1] * speaker_gain).clamp(-1.0, 1.0);
        }
        if let Some(haptic) = haptics.get(i) {
            frame[2] = (haptic[0] * gain).clamp(-1.0, 1.0);
            frame[3] = (haptic[1] * gain).clamp(-1.0, 1.0);
        }
    }
}

fn entry(route: usize) -> usize {
    ROUTE_TABLE + (route - ROUTE_FIRST) * 4
}

fn rel(from: usize, to: usize) -> Option<i32> {
    i32::try_from(to as i64 - from as i64).ok()
}

fn jmp_rel(from_next: usize, to: usize) -> Option<[u8; 5]> {
    let mut jump = [0xe9, 0, 0, 0, 0];
    jump[1..].copy_from_slice(&rel(from_next, to)?.to_le_bytes());
    Some(jump)
}

/// Installs the Pad speaker/radio sites: creates the `Pad` group alongside
/// `PadHaptics`, redirects route-6 audio to it and bubbles the radio's route.
///
/// # Safety
/// The title image is mapped at `base` and nothing of it runs yet.
unsafe fn hook_pad_speaker(base: usize) -> bool {
    // SAFETY: all addresses are fixed offsets inside the verified title image.
    let bytes = |at: usize, len: usize| unsafe { std::slice::from_raw_parts((base + at) as *const u8, len) };
    // SAFETY: route table entries are i32 offsets from ROUTE_TABLE.
    let table = |route: usize| unsafe { std::ptr::read_unaligned((base + entry(route)) as *const i32) };
    let points_at = |route: usize, target: usize| (ROUTE_TABLE as i64 + i64::from(table(route))) == target as i64;
    if bytes(PAD_HAPTICS_TAIL, PAD_HAPTICS_TAIL_BYTES.len()) != PAD_HAPTICS_TAIL_BYTES
        || bytes(ROUTE_REWRITE, ROUTE_REWRITE_BYTES.len()) != ROUTE_REWRITE_BYTES
        || bytes(ROUTE6_BRANCH, ROUTE6_BRANCH_BYTES.len()) != ROUTE6_BRANCH_BYTES
        || bytes(SEND, SEND_PROLOGUE.len()) != SEND_PROLOGUE
        || bytes(RADIO_GROUP_STORE, RADIO_GROUP_STORE_BYTES.len()) != RADIO_GROUP_STORE_BYTES
        || bytes(RADIO_UPDATE, RADIO_UPDATE_PROLOGUE.len()) != RADIO_UPDATE_PROLOGUE
        || bytes(SOUND_OF_HANDLE, SOUND_OF_HANDLE_PROLOGUE.len()) != SOUND_OF_HANDLE_PROLOGUE
        || bytes(SOUND_STOP, SOUND_STOP_PROLOGUE.len()) != SOUND_STOP_PROLOGUE
        || bytes(REGISTER_GROUP, REGISTER_GROUP_PROLOGUE.len()) != REGISTER_GROUP_PROLOGUE
        || bytes(CREATE_GROUP, CREATE_GROUP_PROLOGUE.len()) != CREATE_GROUP_PROLOGUE
        || !points_at(ROUTE_SPEAKER, ROUTE_NONE_TARGET)
        || !points_at(ROUTE_SPEAKER + 1, ROUTE_HAPTICS_TARGET)
    {
        return false;
    }
    let only_radio = ONLY_RADIO.load(Ordering::Relaxed);
    if only_radio
        && (bytes(ROUTE_CHOICE, ROUTE_CHOICE_BYTES.len()) != ROUTE_CHOICE_BYTES
            || bytes(DRY_ROUTE, DRY_ROUTE_BYTES.len()) != DRY_ROUTE_BYTES)
    {
        return false;
    }
    let Ok(raw_data) = enginehook_seam::near_data(base + ROUTE_TABLE, 32) else {
        return false;
    };
    let data = (raw_data + 7) & !7;
    let slot = data;
    let radio_flag = data + 8;
    // SAFETY: uninitialised writable near data reserved for these two atomics.
    unsafe {
        std::ptr::write(slot as *mut AtomicU32, AtomicU32::new(2));
        std::ptr::write(radio_flag as *mut AtomicU32, AtomicU32::new(0));
    }

    const TAIL: usize = 0;
    const ROUTE: usize = 16;
    const REWRITE: usize = 32;
    const SELECTOR: usize = 64;
    const CHOOSER: usize = 160;
    const DRY: usize = 224;
    const RADIO: usize = 256;
    const PAGE_LEN: usize = 320;
    let arena_target = base + PAD_HAPTICS_TAIL;
    // SAFETY: arena_target is mapped; page is a fresh RX page within rel32.
    let Ok(page) = enginehook_seam::place_code_at(arena_target, |page| {
        let mut buf = vec![0u8; PAGE_LEN];
        let put = |buf: &mut Vec<u8>, at: usize, code: &[u8]| buf[at..at + code.len()].copy_from_slice(code);
        put(&mut buf, TAIL, &absolute_jump(after_pad_haptics as *const () as usize));
        put(&mut buf, ROUTE, &absolute_jump(speaker_route as *const () as usize));
        let slot_rel = rel(page + REWRITE + 6, slot).ok_or(enginehook_seam::DetourError::NoRoom(page))?;
        let mut load = [0x8b, 0x3d, 0, 0, 0, 0];
        load[2..].copy_from_slice(&slot_rel.to_le_bytes());
        put(&mut buf, REWRITE, &load);
        put(&mut buf, REWRITE + 6, &absolute_jump(base + ROUTE_REWRITE_NEXT));
        put(&mut buf, SELECTOR, &selector_six(std::ptr::from_ref(&PAD_ROUTE) as usize, base + SEND, base + ROUTE6_CASE));
        if only_radio {
            let chooser = route_chooser(page + CHOOSER, radio_flag, page + SELECTOR, base + ROUTE_CHOICE_NEXT, base + ROUTE6_CASE)
                .ok_or(enginehook_seam::DetourError::NoRoom(page))?;
            put(&mut buf, CHOOSER, &chooser);
            put(&mut buf, DRY, &dry_chooser(base + DRY_ROUTE + DRY_ROUTE_BYTES.len()));
        }
        let radio = radio_stub(
            page + RADIO,
            radio_flag,
            base + RADIO_GROUP_STORE_NEXT,
            if only_radio { RADIO_ALONE } else { ROUTE_SPEAKER as u8 },
        )
        .ok_or(enginehook_seam::DetourError::NoRoom(page))?;
        put(&mut buf, RADIO, &radio);
        Ok(buf)
    }) else {
        return false;
    };
    let tail = match jmp_rel(base + PAD_HAPTICS_TAIL + PAD_HAPTICS_TAIL_BYTES.len(), page + TAIL) { Some(j) => j, None => return false };
    let route_new = page + ROUTE;
    let route_rel = match rel(base + ROUTE_TABLE, route_new) { Some(r) => r, None => return false };
    let old_entry = table(ROUTE_SPEAKER).to_le_bytes();
    let rewrite = match jmp_rel(base + ROUTE_REWRITE + 5, page + REWRITE) { Some(j) => j, None => return false };
    let selector_branch = match branch_to(base + ROUTE6_BRANCH, page + SELECTOR) { Some(j) => j, None => return false };
    let choice_jump = if only_radio {
        let mut c = [0u8; ROUTE_CHOICE_BYTES.len()];
        match jmp_rel(base + ROUTE_CHOICE + 5, page + CHOOSER) { Some(j) => c[..5].copy_from_slice(&j), None => return false }
        c[5..9].copy_from_slice(&[0x0f, 0x1f, 0x40, 0x00]);
        let mut d = [0u8; DRY_ROUTE_BYTES.len()];
        match jmp_rel(base + DRY_ROUTE + 5, page + DRY) { Some(j) => d[..5].copy_from_slice(&j), None => return false }
        d[5..7].copy_from_slice(&[0x66, 0x90]);
        Some((c, d))
    } else {
        None
    };
    // Hook the radio update before patching it, using the full 19-byte prologue.
    // SAFETY: prologue bytes were verified above; no relative operands.
    if unsafe {
        enginehook_seam::detour(
            base + RADIO_UPDATE,
            &RADIO_UPDATE_PROLOGUE,
            &[],
            radio_update as *const () as usize,
            &RADIO_ORIGINAL,
        )
    }
    .is_err()
    {
        return false;
    }
    let mut radio_store = [0u8; 9];
    match jmp_rel(base + RADIO_GROUP_STORE + 5, page + RADIO) {
        Some(j) => {
            radio_store[..5].copy_from_slice(&j);
            radio_store[5..9].copy_from_slice(&[0x0f, 0x1f, 0x40, 0x00]);
        }
        None => return false,
    }
    // SAFETY: every old/new slice matches the verified bytes in the title.
    let patched = unsafe {
        enginehook_seam::patch(base + PAD_HAPTICS_TAIL, &PAD_HAPTICS_TAIL_BYTES, &tail).is_ok()
            && enginehook_seam::patch(base + entry(ROUTE_SPEAKER), &old_entry, &route_rel.to_le_bytes()).is_ok()
            && enginehook_seam::patch(base + ROUTE_REWRITE, &ROUTE_REWRITE_BYTES[..5], &rewrite).is_ok()
            && enginehook_seam::patch(base + RADIO_GROUP_STORE, &RADIO_GROUP_STORE_BYTES, &radio_store).is_ok()
            && match choice_jump {
                Some((choice, dry)) => {
                    enginehook_seam::patch(base + ROUTE_CHOICE, &ROUTE_CHOICE_BYTES, &choice).is_ok()
                        && enginehook_seam::patch(base + DRY_ROUTE, &DRY_ROUTE_BYTES, &dry).is_ok()
                }
                None => enginehook_seam::patch(base + ROUTE6_BRANCH, &ROUTE6_BRANCH_BYTES, &selector_branch).is_ok(),
            }
    };
    if !patched {
        return false;
    }
    ROUTE_SLOT.store(slot, Ordering::Release);
    RADIO_SLOT.store(radio_flag, Ordering::Release);
    RADIO_BASE.store(base, Ordering::Release);
    tracing::info!(only_radio, "haptics: pad speaker hook installed (Pad group, route 6, police radio)");
    true
}

fn start_player() {
    if STOPPING.load(Ordering::Acquire) || PLAYER_STARTED.swap(true, Ordering::AcqRel) {
        return;
    }
    *lock_ring() = Some(Ring::new(RING));
    *lock_speaker() = Some(Ring::new(RING));
    ACTIVE.store(true, Ordering::Release);
    if let Err(error) = std::thread::Builder::new()
        .name("haptics".into())
        .spawn(player::run)
    {
        ACTIVE.store(false, Ordering::Release);
        PLAYER_STARTED.store(false, Ordering::Release);
        tracing::warn!(%error, "haptics: could not start the actuator player");
    }
}

/// Installs the mixer hook and starts the player. `image_base` is the title's
/// mapped image base. Safe to call once during boot. `ENGINEHOOK_DS_HAPTICS=off`
/// leaves the title completely untouched.
///
/// # Safety
/// The title image is mapped at `image_base` and nothing of it has run yet.
pub unsafe fn install(image_base: usize) {
    let setting = parse_setting(env_first(&["ENGINEHOOK_DS_HAPTICS", "LARP_DS_HAPTICS"]).as_deref());
    if setting == HapticsSetting::Off {
        tracing::info!("haptics: off (ENGINEHOOK_DS_HAPTICS=0); DualSense uses ordinary rumble");
        return;
    }
    // Without the pad nothing of the title is touched and nothing looks for one
    // every other second, as in EngineHook itself.
    if setting != HapticsSetting::On && !enginehook_pads::dualsense_present() {
        tracing::info!("haptics: no DualSense at the start; ordinary rumble (one that is connected later has it from the next start)");
        return;
    }
    let raw = env_first(&["ENGINEHOOK_HAPTICS_GAIN_DB", "LARP_HAPTICS_GAIN_DB"]);
    let default_db = if crate::feel::installed() { PS5_GAIN_DEFAULT_DB } else { DEFAULT_GAIN_DB };
    let db = parse_gain_db(raw.as_deref(), default_db);
    set_gain_db(db);
    let speaker_raw = env_first(&["ENGINEHOOK_DS_SPEAKER_GAIN_DB", "LARP_DS_SPEAKER_GAIN_DB"]);
    let speaker_db = parse_gain_db(speaker_raw.as_deref(), 0.0);
    set_speaker_gain_db(speaker_db);
    let speaker_text = env_first(&["ENGINEHOOK_DS_SPEAKER", "LARP_DS_SPEAKER"]);
    let only_radio = only_police_radio(speaker_text.as_deref());
    let speaker = speaker_enabled(speaker_text.as_deref()) || only_radio;
    let radio_text = env_first(&["ENGINEHOOK_DS_POLICE_RADIO", "LARP_DS_POLICE_RADIO"]);
    let radio = only_radio || parse_setting(radio_text.as_deref()) != HapticsSetting::Off;
    SPEAKER.store(speaker, Ordering::Relaxed);
    ONLY_RADIO.store(only_radio, Ordering::Relaxed);
    RADIO.store(radio, Ordering::Relaxed);
    LOG.store(env_flag(&["ENGINEHOOK_HAPTICS_LOG", "LARP_HAPTICS_LOG"]), Ordering::Relaxed);

    let target = image_base + OUTPUT_STEP;
    // SAFETY: target is mapped at image_base; fixed title identity checked by boot.
    let actual = unsafe { std::slice::from_raw_parts(target as *const u8, OUTPUT_PROLOGUE.len()) };
    if actual != OUTPUT_PROLOGUE {
        tracing::warn!("haptics: mixer output step does not match this title build; DualSense haptics left off");
        return;
    }
    IMAGE.store(image_base, Ordering::Release);
    // SAFETY: first OUTPUT_PROLOGUE bytes are whole instructions, installed
    // before the title runs; the hook and trampoline live for the process.
    let hooked = unsafe {
        enginehook_seam::detour(target, &OUTPUT_PROLOGUE, &[], output_step as *const () as usize, &ORIGINAL)
    };
    if let Err(error) = hooked {
        tracing::warn!(%error, "haptics: could not hook the mixer output step; DualSense haptics left off");
        return;
    }
    if speaker {
        // SAFETY: we are before the title runs and IMAGE is already published.
        let installed = unsafe { hook_pad_speaker(image_base) };
        if !installed {
            SPEAKER.store(false, Ordering::Relaxed);
            RADIO.store(false, Ordering::Relaxed);
            ONLY_RADIO.store(false, Ordering::Relaxed);
            tracing::warn!("haptics: pad-speaker title sites do not match; speaker left off");
        }
    }
    HOOKED.store(true, Ordering::Release);
    start_player();
    tracing::info!(
        gain_db = db,
        speaker_db,
        speaker = SPEAKER.load(Ordering::Relaxed),
        only_radio,
        police_radio = RADIO.load(Ordering::Relaxed),
        "haptics: mixer hook ready; waiting for a DualSense on USB or Bluetooth"
    );
}

pub fn stop() {
    if !HOOKED.load(Ordering::Acquire) {
        return;
    }
    STOPPING.store(true, Ordering::Release);
    ACTIVE.store(false, Ordering::Release);
    set_playing(false);
    enginehook_pads::haptics::set_streaming(false);
    if let Some(ring) = lock_ring().as_mut() {
        ring.clear();
    }
    if let Some(ring) = lock_speaker().as_mut() {
        ring.clear();
    }
}

mod player {
    use super::*;
    use windows::Win32::Foundation::{PROPERTYKEY, RPC_E_CHANGED_MODE};
    use windows::Win32::Media::Audio::{
        AUDCLNT_SHAREMODE_SHARED, DEVICE_STATE_ACTIVE, IAudioClient, IAudioRenderClient, IMMDevice,
        IMMDeviceEnumerator, MMDeviceEnumerator, eRender,
    };
    use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PropVariantClear, PropVariantToString};
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, CoTaskMemFree, STGM_READ,
    };
    use windows::core::GUID;

    const FRIENDLY_NAME: PROPERTYKEY = PROPERTYKEY {
        fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0),
        pid: 14,
    };
    /// Buffer requested from WASAPI (100 ns units); how full we keep it (frames).
    const BUFFER_HNS: i64 = 400_000;
    const TARGET_FRAMES: u32 = RATE / 1000 * 25;
    const FLOAT_TAG: u16 = 3;
    const PCM_TAG: u16 = 1;
    const EXTENSIBLE_TAG: u16 = 0xfffe;
    const FLOAT_SUBTYPE: GUID = GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71);

    pub(super) fn run() {
        // SAFETY: COM on this thread of ours. A changed mode still leaves COM usable.
        let init = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if init.is_err() && init != RPC_E_CHANGED_MODE {
            tracing::warn!(error = %init, "haptics: no COM on the player thread; not played");
            return;
        }
        let bluetooth = parse_setting(env_first(&["ENGINEHOOK_DS_BLUETOOTH", "LARP_DS_BT_HAPTICS"]).as_deref());
        let bluetooth_speaker = parse_setting(env_first(&["ENGINEHOOK_DS_BT_SPEAKER", "LARP_DS_BT_SPEAKER"]).as_deref()) != HapticsSetting::Off;
        let mut waiting = false;
        while !stopping() {
            match unsafe { find_and_play() } {
                Ok(Some(name)) => {
                    // It ended without an error: stopped, or an endpoint in a
                    // format that is not played. Never ask again at once.
                    waiting = false;
                    tracing::debug!(endpoint = %name, "haptics: the endpoint is let go");
                    if sleep_unless_stopping(Duration::from_secs(2)) {
                        break;
                    }
                }
                // No cable: a DualSense on Bluetooth, when one is connected.
                Ok(None) if bluetooth != HapticsSetting::Off && let Some(link) = enginehook_pads::BluetoothStream::open() => {
                    waiting = false;
                    super::bluetooth::play(&link, bluetooth_speaker);
                    if sleep_unless_stopping(Duration::from_secs(2)) {
                        break;
                    }
                }
                Ok(None) => {
                    if !waiting {
                        waiting = true;
                        tracing::info!(
                            "haptics: waiting for a DualSense, by its USB audio endpoint or on Bluetooth (ordinary rumble stays on meanwhile)"
                        );
                    }
                    if sleep_unless_stopping(Duration::from_secs(2)) {
                        break;
                    }
                }
                Err(error) => {
                    if !waiting {
                        waiting = true;
                        tracing::info!(%error, "haptics: no usable DualSense USB audio endpoint yet; trying again");
                    }
                    if sleep_unless_stopping(Duration::from_secs(2)) {
                        break;
                    }
                }
            }
        }
        // SAFETY: balances CoInitializeEx above.
        unsafe { CoUninitialize() };
    }

    fn sleep_unless_stopping(duration: Duration) -> bool {
        let until = Instant::now() + duration;
        while Instant::now() < until {
            if stopping() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        stopping()
    }

    fn is_dualsense(name: &str) -> bool {
        name.contains("DualSense") || name.contains("Wireless Controller")
    }

    unsafe fn friendly_name(device: &IMMDevice) -> Option<String> {
        // SAFETY: property store and PROPVARIANT are freed here.
        unsafe {
            let store = device.OpenPropertyStore(STGM_READ).ok()?;
            let mut value: PROPVARIANT = store.GetValue(&FRIENDLY_NAME).ok()?;
            let mut buffer = [0u16; 512];
            let text = match PropVariantToString(&value, &mut buffer) {
                Ok(()) => {
                    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
                    Some(String::from_utf16_lossy(&buffer[..end]))
                }
                Err(_) => None,
            };
            let _ = PropVariantClear(&mut value);
            text
        }
    }

    unsafe fn candidates() -> windows::core::Result<Vec<(IMMDevice, String)>> {
        // SAFETY: COM objects owned locally, dropped at the end.
        unsafe {
            let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let list = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            let count = list.GetCount()?;
            let mut found = Vec::new();
            for index in 0..count {
                let Ok(device) = list.Item(index) else {
                    continue;
                };
                let Some(name) = friendly_name(&device) else {
                    continue;
                };
                if is_dualsense(&name) {
                    tracing::debug!(name, "haptics: found controller audio endpoint");
                    found.push((device, name));
                }
            }
            Ok(found)
        }
    }

    struct Format {
        float: bool,
        channels: usize,
        rate: u32,
    }

    unsafe fn inspect_format(format: *const windows::Win32::Media::Audio::WAVEFORMATEX) -> Option<Format> {
        if format.is_null() {
            return None;
        }
        // SAFETY: valid WAVEFORMATEX from GetMixFormat.
        let f = unsafe { *format };
        let float = f.wFormatTag == FLOAT_TAG
            || (f.wFormatTag == EXTENSIBLE_TAG && f.cbSize >= 22 && {
                // WAVEFORMATEXTENSIBLE: SubFormat follows the 18-byte base header
                // and the 6 bytes of valid bits / channel mask.
                let sub = unsafe { (format as *const u8).add(24).cast::<GUID>().read_unaligned() };
                sub == FLOAT_SUBTYPE
            });
        let pcm16 = f.wFormatTag == PCM_TAG && f.wBitsPerSample == 16;
        (float || pcm16).then_some(Format {
            float,
            channels: usize::from(f.nChannels),
            rate: f.nSamplesPerSec,
        })
    }

    /// Activates the endpoint and reads its mix format. Returns the channel
    /// count, dropping the client. Only a 4-channel endpoint is a USB DualSense
    /// (its speaker is channels 1-2 and its actuators channels 3-4).
    unsafe fn probe_channels(device: &IMMDevice) -> windows::core::Result<usize> {
        // SAFETY: format freed after reading.
        unsafe {
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
            let format = client.GetMixFormat()?;
            let channels = inspect_format(format).map(|f| f.channels).ok_or_else(|| {
                windows::core::Error::new(windows::Win32::Foundation::E_FAIL, "unsupported controller mix format")
            });
            CoTaskMemFree(Some(format as *const std::ffi::c_void));
            channels
        }
    }

    unsafe fn find_and_play() -> windows::core::Result<Option<String>> {
        // SAFETY: COM calls built and balanced inside play_device.
        let list = unsafe { candidates()? };
        for (device, name) in list {
            match unsafe { probe_channels(&device) } {
                Ok(4) => {}
                Ok(channels) => {
                    tracing::debug!(name, channels, "haptics: skipping non-4-channel controller endpoint");
                    continue;
                }
                Err(error) => {
                    tracing::debug!(name, %error, "haptics: skipping unavailable controller endpoint");
                    continue;
                }
            }
            match unsafe { play_device(&device, &name) } {
                Ok(()) => return Ok(Some(name)),
                Err(error) => {
                    tracing::debug!(name, %error, "haptics: controller endpoint did not play; trying the next");
                }
            }
        }
        Ok(None)
    }

    /// Opens the endpoint, starts the shared stream, and plays until it fails
    /// or the game exits. Returns `Ok(())` only on a normal stop request.
    unsafe fn play_device(device: &IMMDevice, name: &str) -> windows::core::Result<()> {
        // SAFETY: WASAPI calls use parameters built here; the render buffer is
        // written only between GetBuffer and ReleaseBuffer.
        unsafe {
            let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
            let format = client.GetMixFormat()?;
            let Some(info) = inspect_format(format) else {
                CoTaskMemFree(Some(format as *const std::ffi::c_void));
                tracing::debug!(name, "haptics: controller mix format is not float/16-bit PCM");
                return Ok(());
            };
            if info.channels != 4 || info.rate != RATE {
                tracing::debug!(name, channels = info.channels, rate = info.rate, "haptics: endpoint is not 48 kHz 4-channel");
                CoTaskMemFree(Some(format as *const std::ffi::c_void));
                return Ok(());
            }
            let initialized = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, BUFFER_HNS, 0, format, None);
            CoTaskMemFree(Some(format as *const std::ffi::c_void));
            initialized?;

            let buffer_frames = client.GetBufferSize()?;
            let target = TARGET_FRAMES.min(buffer_frames);
            if target == 0 {
                return Ok(());
            }
            let render: IAudioRenderClient = client.GetService()?;
            let mut frames = vec![[0.0f32; 2]; buffer_frames as usize];
            let mut speaker_frames = vec![[0.0f32; 2]; buffer_frames as usize];
            let mut mixed = vec![0.0f32; buffer_frames as usize * info.channels];
            let mut hum = Hum::default();
            let mut band = Band::new();

            client.Start()?;
            // From here on, tell the pads crate to clear the DualSense's
            // rumble-emulation bits; dropping this guard restores them.
            struct Streaming;
            impl Drop for Streaming {
                fn drop(&mut self) {
                    set_playing(false);
                    enginehook_pads::haptics::set_streaming(false);
                }
            }
            enginehook_pads::haptics::set_streaming(true);
            set_playing(true);
            let _streaming = Streaming;
            tracing::info!(endpoint = name, "haptics: playing through the DualSense actuators");

            let mut logged = Instant::now();
            let mut played = 0u64;
            let mut starved = 0u64;
            while !stopping() {
                std::thread::sleep(Duration::from_millis(3));
                if stopping() {
                    break;
                }
                let padding = client.GetCurrentPadding()?;
                if padding >= target {
                    continue;
                }
                let want = (target - padding) as usize;
                let (got_ring, stats) = {
                    let mut guard = lock_ring();
                    let Some(ring) = guard.as_mut() else {
                        return Ok(());
                    };
                    ring.trim(BACKLOG);
                    let got = ring.pop_into(&mut frames[..want]);
                    let stats = (ring.frames, ring.dropped, ring.peak);
                    if LOG.load(Ordering::Relaxed) && logged.elapsed() >= Duration::from_secs(5) {
                        ring.frames = 0;
                        ring.dropped = 0;
                        ring.peak = 0.0;
                    }
                    (got, stats)
                };
                let (got_speaker, speaker_stats) = if SPEAKER.load(Ordering::Relaxed) {
                    let mut guard = lock_speaker();
                    let Some(ring) = guard.as_mut() else {
                        return Ok(());
                    };
                    ring.trim(BACKLOG);
                    let got = ring.pop_into(&mut speaker_frames[..want]);
                    let stats = (ring.frames, ring.dropped, ring.peak);
                    if LOG.load(Ordering::Relaxed) && logged.elapsed() >= Duration::from_secs(5) {
                        ring.frames = 0;
                        ring.dropped = 0;
                        ring.peak = 0.0;
                    }
                    (got, stats)
                } else {
                    (0, (0, 0, 0.0))
                };
                let motors = enginehook_pads::haptics::motors();
                let humming = motors != (0.0, 0.0);
                let got = got_ring.max(got_speaker).max(if humming { want } else { 0 });
                if got > 0 {
                    frames[got_ring..got].fill([0.0; 2]);
                    speaker_frames[got_speaker..got].fill([0.0; 2]);
                    for frame in &mut frames[..got] {
                        *frame = band.push(*frame);
                    }
                    let gain = gain();
                    let speaker_gain = f32::from_bits(SPEAKER_GAIN.load(Ordering::Relaxed));
                    hum.add(&mut frames[..got], motors, 1.0 / gain);
                    let out = &mut mixed[..got * info.channels];
                    interleave(&frames[..got], &speaker_frames[..got], gain, speaker_gain, info.channels, out);
                    let data = render.GetBuffer(got as u32)?;
                    if info.float {
                        std::ptr::copy_nonoverlapping(out.as_ptr(), data.cast::<f32>(), out.len());
                    } else {
                        let data = std::slice::from_raw_parts_mut(data.cast::<i16>(), out.len());
                        for (d, &s) in data.iter_mut().zip(out.iter()) {
                            *d = (s * 32767.0) as i16;
                        }
                    }
                    render.ReleaseBuffer(got as u32, 0)?;
                    played += got as u64;
                } else if padding == 0 {
                    starved += 1;
                }
                if LOG.load(Ordering::Relaxed) && logged.elapsed() >= Duration::from_secs(5) {
                    let secs = logged.elapsed().as_secs_f32();
                    tracing::info!(
                        mixer_frames_per_s = stats.0 as f32 / secs,
                        speaker_frames_per_s = speaker_stats.0 as f32 / secs,
                        haptic_frames_per_s = played as f32 / secs,
                        dropped = stats.1,
                        peak_db = 20.0 * stats.2.max(1e-9).log10(),
                        speaker_peak_db = 20.0 * speaker_stats.2.max(1e-9).log10(),
                        route6 = ROUTED.swap(0, Ordering::Relaxed),
                        starved,
                        "haptics: levels"
                    );
                    logged = Instant::now();
                    played = 0;
                    starved = 0;
                }
            }
            let _ = client.Stop();
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn haptic_setting_reads_off_auto_and_on() {
        assert_eq!(parse_setting(None), HapticsSetting::Auto);
        assert_eq!(parse_setting(Some(" ")), HapticsSetting::Auto);
        assert_eq!(parse_setting(Some("off")), HapticsSetting::Off);
        assert_eq!(parse_setting(Some("0")), HapticsSetting::Off);
        assert_eq!(parse_setting(Some("FALSE")), HapticsSetting::Off);
        assert_eq!(parse_setting(Some("1")), HapticsSetting::On);
        assert_eq!(parse_setting(Some("On")), HapticsSetting::On);
        assert_eq!(parse_setting(Some("auto")), HapticsSetting::Auto);
    }

    #[test]
    fn gain_is_linear_and_clamped_to_the_safe_range() {
        assert!((gain_from_text(None, DEFAULT_GAIN_DB) - 10f32.powf(8.0 / 20.0)).abs() < 1e-5);
        assert!((gain_from_text(Some("0"), 8.0) - 1.0).abs() < 1e-6);
        assert!((gain_from_text(Some("100"), 8.0) - 10f32.powf(24.0 / 20.0)).abs() < 1e-4);
        assert!((gain_from_text(Some("-100"), 8.0) - 10f32.powf(-24.0 / 20.0)).abs() < 1e-4);
        assert!((gain_from_text(Some("not a number"), 3.0) - 10f32.powf(3.0 / 20.0)).abs() < 1e-5);
    }

    #[test]
    fn ring_keeps_the_newest_frames_and_pops_in_order() {
        let mut ring = Ring::new(4);
        ring.push(&[1.0, 2.0, 3.0], &[-1.0, -2.0, -3.0]);
        assert_eq!(ring.len, 3);
        assert_eq!(ring.frames, 1);
        let mut out = [[0.0; 2]; 2];
        assert_eq!(ring.pop_into(&mut out), 2);
        assert_eq!(out, [[1.0, -1.0], [2.0, -2.0]]);
        ring.push(&[4.0, 5.0, 6.0, 7.0], &[-4.0, -5.0, -6.0, -7.0]);
        assert_eq!(ring.len, 4);
        assert_eq!(ring.dropped, 1, "oldest frame lost on overflow");
        let mut all = [[0.0; 2]; 8];
        assert_eq!(ring.pop_into(&mut all), 4);
        assert_eq!(all[..4], [[4.0, -4.0], [5.0, -5.0], [6.0, -6.0], [7.0, -7.0]]);
        assert_eq!(ring.pop_into(&mut all), 0);
    }

    #[test]
    fn ring_trim_drops_the_oldest_backlog() {
        let mut ring = Ring::new(8);
        for i in 0..6 {
            ring.push(&[i as f32], &[i as f32]);
        }
        ring.trim(2);
        assert_eq!(ring.len, 2);
        let mut out = [[0.0; 2]; 2];
        ring.pop_into(&mut out);
        assert_eq!(out, [[4.0, 4.0], [5.0, 5.0]]);
    }

    #[test]
    fn interleave_puts_speaker_on_one_two_and_haptics_on_three_four() {
        let frames = [[1.0, -1.0], [0.5, -0.5]];
        let speaker = [[0.25, -0.25], [0.75, -0.75]];
        let mut out = [9.0f32; 8];
        interleave(&frames, &speaker, 1.0, 1.0, 4, &mut out);
        assert_eq!(out, [0.25, -0.25, 1.0, -1.0, 0.75, -0.75, 0.5, -0.5]);
        interleave(&frames, &speaker, 2.0, 2.0, 4, &mut out);
        assert_eq!(out, [0.5, -0.5, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0], "clamped at full scale");
        interleave(&frames, &speaker, 2.0, 2.0, 2, &mut out);
        assert!(out.iter().all(|&x| x == 0.0), "stereo endpoints get silence");
        let silent = [[0.0f32; 2]; 2];
        interleave(&frames, &silent, 1.0, 1.0, 4, &mut out);
        assert_eq!(&out[0..2], &[0.0, 0.0], "speaker channels stay silent when speaker is off");
    }

    #[test]
    fn speaker_and_police_radio_settings_match_tequila() {
        assert!(!speaker_enabled(None));
        assert!(!speaker_enabled(Some("off")));
        assert!(speaker_enabled(Some("1")));
        assert!(speaker_enabled(Some("on")));
        assert!(!speaker_enabled(Some("police")));
        assert!(only_police_radio(Some(" POLICE ")));
        assert!(!only_police_radio(Some("1")));
        assert_eq!(parse_gain_db(None, PS5_GAIN_DEFAULT_DB), -6.0);
        assert_eq!(parse_gain_db(Some(" 3 "), PS5_GAIN_DEFAULT_DB), 3.0);
    }

    #[test]
    fn selector_six_and_radio_stub_keep_tequila_instruction_layout() {
        let selector = selector_six(0x1122_3344_5566_7788, 0xAABB_CCDD_EEFF_0011, 0x1234_5678_9ABC_DEF0);
        assert_eq!(selector.len(), 94);
        assert_eq!(&selector[23..25], &[0x48, 0xb8], "movabs rax, route-address");
        assert_eq!(&selector[25..33], &0x1122_3344_5566_7788u64.to_le_bytes());
        assert_eq!(&selector[45..47], &[0x48, 0xb8], "movabs rax, SEND");
        assert_eq!(&selector[47..55], &0xAABB_CCDD_EEFF_0011u64.to_le_bytes());
        assert_eq!(&selector[55..57], &[0xff, 0xd0], "call rax");
        assert_eq!(&selector[80..86], &[0xff, 0x25, 0, 0, 0, 0], "absolute tail jump");
        assert_eq!(&selector[86..94], &0x1234_5678_9ABC_DEF0u64.to_le_bytes());
        let stub = radio_stub(0x2000_0000, 0x2000_0100, 0x3000_0000, 0x7e).expect("near flag");
        assert_eq!(stub.len(), 44);
        assert_eq!(&stub[0..9], &RADIO_GROUP_STORE_BYTES);
        assert_eq!(&stub[9..11], &[0xf7, 0x05]);
        assert_eq!(i32::from_le_bytes(stub[11..15].try_into().unwrap()), 0x100 - 19);
        assert_eq!(&stub[15..19], &1u32.to_le_bytes());
        assert_eq!(stub[29], 0x7e);
        assert_eq!(&stub[36..44], &0x3000_0000u64.to_le_bytes());
    }

    #[test]
    fn hum_uses_both_grips_and_resets_when_motors_stop() {
        let mut hum = Hum::default();
        let mut frames = [[0.0; 2]; 1000];
        hum.add(&mut frames, (1.0, 1.0), 1.0);
        assert!(frames.iter().any(|f| f[0] > 0.0));
        assert!(frames.iter().any(|f| f[1] > 0.0));
        assert!(frames.iter().any(|f| f[0] < 0.0));
        hum.t = 17;
        let mut silent = [[0.0; 2]; 4];
        hum.add(&mut silent, (0.0, 0.0), 1.0);
        assert_eq!(hum.t, 0);
        assert!(silent.iter().all(|f| *f == [0.0, 0.0]));
    }
}
