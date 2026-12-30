//! PS5 haptic feel in the Xbox build 1.0.2.1, adapted from Tequila's
//! `tequila-input/src/feel.rs` (originally larp-more-better v0.8.1,
//! GPL-3.0-or-later).
//!
//! With `ENGINEHOOK_DS_PS5_FEEL=auto` (the default) the changes go in only
//! when a DualSense is attached at startup; `on` installs them regardless and
//! `off` leaves the title stock. While a DualSense is open (rechecked by a
//! small watcher thread so hot-plugging works):
//!
//! * the title's `PadHaptics` mixer gain becomes the PS5 build's gain;
//! * engine haptics settings are looked up with the PS5's per-vehicle keys
//!   (falling back to the Xbox build's key when the PS5 key is zero);
//! * pad-shake requests use the PS5's motor levels, and the separate Xbox
//!   "tracks" path is silenced while the DualSense plays those shakes through
//!   `PadHaptics` instead (USB haptics streaming).
//!
//! Every hook leaves the title's stock function to be called when no
//! DualSense is open, and all sites are byte-checked before patching.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const GAIN_NAME: usize = 0x5ad_0dd4;
const XBOX_GAIN: [u8; 5] = [0xba, 0x1b, 0x18, 0x13, 0xf6];
const PS5_GAIN: [u8; 5] = [0xba, 0x79, 0xf1, 0x2a, 0xe4];

const LOOKUP: usize = 0x83_ca10;
const LOOKUP_ENTRY: [u8; 7] = [0xff, 0xc9, 0x83, 0xf9, 0x04, 0x77, 0x1b];
const FIND: usize = 0x83_ca40;
const CLASSES: u32 = 0x17;
const XBOX_KEYS: [u32; 5] = [0x4e02_24c1, 0xe585_9c7d, 0x27f0_c939, 0x4e02_24c1, 0xfcd1_a8e2];
const PS5_KEYS: [u32; 5] = [0xb021_20b1, 0x95e6_2057, 0x9fee_c5bd, 0, 0x8097_c4c8];

const SHAKE: usize = 0x112_d920;
const SHAKE_ENTRY: [u8; 12] = [0x48, 0x83, 0xec, 0x38, 0xc5, 0xf2, 0x59, 0x05, 0x64, 0xa8, 0x71, 0x05];
const TRACKS: usize = 0x223_4860;
const TRACKS_ENTRY: [u8; 12] = [0x48, 0x83, 0xec, 0x38, 0xc5, 0xf2, 0x59, 0x05, 0x24, 0x39, 0x61, 0x04];
const SUBMIT: usize = 0x112_d9d0;
const SHAKE_MANAGER: usize = 0xab7_78d0;

static BASE: AtomicUsize = AtomicUsize::new(0);
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// The PS5-feel patches (including the title's +20 dB `Haptics_PS5_Gain`) went in.
static INSTALLED: AtomicBool = AtomicBool::new(false);

/// Whether the PS5 PadHaptics gain was patched in. Haptics uses this to pick
/// its default gain (-6 dB against the PS5 +20 dB instead of +8 dB).
pub(crate) fn installed() -> bool {
    INSTALLED.load(Ordering::Acquire)
}
static ORIG_LOOKUP: AtomicUsize = AtomicUsize::new(0);
static ORIG_SHAKE: AtomicUsize = AtomicUsize::new(0);
static ORIG_TRACKS: AtomicUsize = AtomicUsize::new(0);

fn ps5_feel_choice(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => "on",
        "0" | "off" | "false" | "no" => "off",
        _ => "auto",
    }
}

fn wanted(raw: Option<&str>, dualsense_present: impl FnOnce() -> bool) -> bool {
    match raw.map(ps5_feel_choice) {
        Some("on") => true,
        Some("off") => false,
        _ => dualsense_present(),
    }
}

fn env_first(keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| std::env::var(key).ok())
}

fn vehicle_class(class: u32) -> Option<usize> {
    class
        .checked_sub(1)
        .filter(|&i| i <= 4 && CLASSES & (1 << i) != 0)
        .map(|i| i as usize)
}

fn engine_keys(index: usize, active: bool) -> impl Iterator<Item = u32> {
    let ps5 = active.then_some(PS5_KEYS[index]).filter(|&key| key != 0);
    ps5.into_iter().chain([XBOX_KEYS[index]])
}

fn ps5_shake(v: f32) -> (i32, i32) {
    let level = if v.is_nan() || v <= 0.0 {
        0
    } else {
        v.min(1.0).mul_add(254.0, 1.0) as i32
    };
    (level, level)
}

fn entry_matches(at: usize, bytes: &[u8]) -> bool {
    // SAFETY: callers pass an RVA inside the verified mapped title image.
    unsafe { std::slice::from_raw_parts(at as *const u8, bytes.len()) == bytes }
}

#[inline]
fn playstation_open() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

#[inline]
fn title_find(key: u32) -> usize {
    let base = BASE.load(Ordering::Acquire);
    // SAFETY: `FIND` is the title's lookup function in the verified image.
    let find: extern "system" fn(u32) -> usize = unsafe { std::mem::transmute(base + FIND) };
    find(key)
}

extern "system" fn engine_lookup(class: u32) -> usize {
    let Some(index) = vehicle_class(class) else {
        return 0;
    };
    let mut last = 0;
    for key in engine_keys(index, playstation_open()) {
        last = title_find(key);
        if last != 0 {
            break;
        }
    }
    last
}

fn submit(duration: i32, (heavy, light): (i32, i32), delay: i32) -> usize {
    let base = BASE.load(Ordering::Acquire);
    // SAFETY: `SUBMIT` and `SHAKE_MANAGER` are the title's shake queue and
    // manager in the verified image, called with its signature.
    let submit: extern "system" fn(usize, i32, i32, i32, i32, i32) -> usize =
        unsafe { std::mem::transmute(base + SUBMIT) };
    submit(base + SHAKE_MANAGER, duration, heavy, duration, light, delay)
}

extern "system" fn shake(duration: i32, intensity: f32, delay: i32) -> usize {
    if playstation_open() {
        return submit(duration, ps5_shake(intensity), delay);
    }
    // SAFETY: the trampoline was published before SHAKE was redirected and
    // keeps the title's calling convention.
    let stock: extern "system" fn(i32, f32, i32) -> usize =
        unsafe { std::mem::transmute(ORIG_SHAKE.load(Ordering::Acquire)) };
    stock(duration, intensity, delay)
}

extern "system" fn tracks(duration: i32, intensity: f32) -> usize {
    // Only while the pad plays `PadHaptics`: over Bluetooth, or with haptics
    // off, nothing else would carry these shakes.
    if playstation_open() && enginehook_pads::haptics::streaming() {
        return 0;
    }
    // SAFETY: the trampoline was published before TRACKS was redirected and
    // keeps the title's calling convention.
    let stock: extern "system" fn(i32, f32) -> usize =
        unsafe { std::mem::transmute(ORIG_TRACKS.load(Ordering::Acquire)) };
    stock(duration, intensity)
}

fn start_watcher(initial: bool) {
    ACTIVE.store(initial, Ordering::Release);
    let spawned = std::thread::Builder::new()
        .name("enginehook: ps5-feel".into())
        .spawn(|| loop {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            let now = enginehook_pads::dualsense_present();
            if ACTIVE.swap(now, Ordering::AcqRel) != now {
                tracing::info!(dualsense = now, "ps5 feel: DualSense {}; PS5 haptics feel {}",
                    if now { "attached" } else { "detached" },
                    if now { "active" } else { "standing by" });
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "ps5 feel: could not start the DualSense watcher; state fixed at startup");
    }
}

/// Installs the PS5-feel sites. Called once before the title runs, after the
/// title image has been verified. `image_base` is the title image's base.
///
/// # Safety
/// The title image is mapped at `image_base` and none of it executes yet.
pub unsafe fn install(image_base: usize) {
    let raw = env_first(&["ENGINEHOOK_DS_PS5_FEEL", "LARP_DS_PS5_FEEL"]);
    let present = || enginehook_pads::dualsense_present();
    if !wanted(raw.as_deref(), present) {
        tracing::info!("ps5 feel: off or no DualSense at startup; title Xbox haptics feel kept");
        return;
    }
    let base = image_base;
    let lookup = base + LOOKUP;
    if !entry_matches(lookup, &LOOKUP_ENTRY) {
        tracing::warn!("ps5 feel: engine-haptics lookup does not match this title build; left stock");
        return;
    }
    BASE.store(base, Ordering::Release);

    let gain = base + GAIN_NAME;
    if entry_matches(gain, &XBOX_GAIN) {
        // SAFETY: a verified `mov edx, imm32` (the gain's name hash) of the
        // title's code, patched before the title runs.
        if let Err(error) = unsafe { enginehook_seam::patch(gain, &XBOX_GAIN, &PS5_GAIN) } {
            tracing::warn!(%error, "ps5 feel: could not apply the PS5 PadHaptics gain");
        }
    } else if !entry_matches(gain, &PS5_GAIN) {
        tracing::warn!("ps5 feel: PadHaptics gain bytes do not match this title build; gain kept stock");
    }
    if entry_matches(gain, &PS5_GAIN) {
        INSTALLED.store(true, Ordering::Release);
    }

    // SAFETY: LOOKUP_ENTRY is a whole 7-byte prologue with no relative
    // operand, verified above and installed before the title runs.
    if let Err(error) = unsafe {
        enginehook_seam::detour(lookup, &LOOKUP_ENTRY, &[], engine_lookup as *const () as usize, &ORIG_LOOKUP)
    } {
        tracing::warn!(%error, "ps5 feel: could not hook the engine-haptics lookup");
        return;
    }

    let shake_at = base + SHAKE;
    if entry_matches(shake_at, &SHAKE_ENTRY) {
        // Byte 8 begins a RIP-relative vmulss memory operand; seam's trampoline
        // keeps the same scalar address when the stock path executes.
        // SAFETY: verified 12-byte prologue with one RIP-relative operand at
        // offset 8, installed before the title runs.
        if let Err(error) = unsafe {
            enginehook_seam::detour(shake_at, &SHAKE_ENTRY, &[8], shake as *const () as usize, &ORIG_SHAKE)
        } {
            tracing::warn!(%error, "ps5 feel: could not hook pad shake; stock shake stays");
        }
    } else {
        tracing::warn!("ps5 feel: pad-shake function does not match this title build; stock shake stays");
    }

    let tracks_at = base + TRACKS;
    if entry_matches(tracks_at, &TRACKS_ENTRY) {
        // SAFETY: verified 12-byte prologue with one RIP-relative operand at
        // offset 8, installed before the title runs.
        if let Err(error) = unsafe {
            enginehook_seam::detour(tracks_at, &TRACKS_ENTRY, &[8], tracks as *const () as usize, &ORIG_TRACKS)
        } {
            tracing::warn!(%error, "ps5 feel: could not hook pad tracks; stock tracks stay");
        }
    } else {
        tracing::warn!("ps5 feel: pad-tracks function does not match this title build; stock tracks stay");
    }

    start_watcher(present());
    tracing::info!("ps5 feel: PS5 haptics gain, engine keys and pad-shake levels installed");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setting_is_on_off_or_auto() {
        for raw in ["1", " on ", "TRUE", "yes"] {
            assert!(wanted(Some(raw), || panic!("forced on must not probe HID")));
        }
        for raw in ["0", " off ", "FALSE", "no"] {
            assert!(!wanted(Some(raw), || panic!("forced off must not probe HID")));
        }
        for raw in [None, Some("auto"), Some(""), Some("weird")] {
            assert!(wanted(raw, || true));
            assert!(!wanted(raw, || false));
        }
    }

    #[test]
    fn vehicle_classes_follow_the_active_class_mask() {
        assert_eq!(vehicle_class(0), None);
        // CLASSES = 0x17: classes 1, 2, 3 and 5 have engine haptics; class 4
        // has none, just like the PS5 build's table says.
        assert_eq!([1, 2, 3, 4, 5].map(|class| vehicle_class(class)), [Some(0), Some(1), Some(2), None, Some(4)]);
        assert_eq!(vehicle_class(6), None);
        assert_eq!(vehicle_class(u32::MAX), None);
    }

    #[test]
    fn engine_keys_use_ps5_keys_and_fall_back_to_xbox() {
        for index in 0..5 {
            let xbox: Vec<u32> = engine_keys(index, false).collect();
            assert_eq!(xbox, [XBOX_KEYS[index]]);
            let ps5: Vec<u32> = engine_keys(index, true).collect();
            if PS5_KEYS[index] == 0 {
                assert_eq!(ps5, [XBOX_KEYS[index]]);
            } else {
                assert_eq!(ps5, [PS5_KEYS[index], XBOX_KEYS[index]]);
            }
        }
    }

    #[test]
    fn ps5_shake_clamps_and_zero_stops_both_motors() {
        assert_eq!(ps5_shake(0.0), (0, 0));
        assert_eq!(ps5_shake(f32::NAN), (0, 0));
        assert_eq!(ps5_shake(-1.0), (0, 0));
        assert_eq!(ps5_shake(1.0), (255, 255));
        assert_eq!(ps5_shake(2.0), (255, 255));
        assert_eq!(ps5_shake(0.5), (128, 128));
    }
}
