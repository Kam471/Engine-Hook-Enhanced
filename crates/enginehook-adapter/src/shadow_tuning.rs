//! Sun (CSM) and nighttime local-light shadow tuning for the verified retail
//! build, adapted from Tequila's `engine/csm_tuning.rs` (itself from
//! `Peacerabbit/lmb-sun-shadow-fix` v0.8.1-shadowfix-3, GPL-3.0-or-later).
//!
//! Why shadows shimmer: the title dynamically drops the cascaded sun shadow
//! map to half resolution and shrinks the local-light shadow bubbles around
//! the player. During camera motion and at night, that makes texels coarse and
//! the light atlas churn, which shows up as blocky or boiling shadows.
//!
//! Off by default: the title's own shadows are left as they are and nothing is
//! hooked. `ENGINEHOOK_SHADOW_FIX=1` switches the full preset on:
//! - The dynamic half-resolution sun-shadow fallback is refused, so the map
//!   stays at the full resolution the title made (2048 -> 1024 at High is
//!   left out).
//! - High's CSM map is raised to 3072x12288, PSSM lambda is 0.78 without making
//!   any cascade coarser than the title's, cascade 0 covers the full frustum,
//!   the local-light shadow atlas base goes from 512 to 1024, the local shadow
//!   bubble is larger (`2.5x`), Tier 3 -> 2 bubble demotion is disabled and more
//!   local lights are promoted into Tier 3.
//!
//! Every hook checks the title-build bytes first and is independently
//! optional; a failed install leaves that part at the title's stock behavior.
//! Settings are read from `ENGINEHOOK_*` variables with `LARP_*` fallbacks
//! (see [`Plan::from_env`]); each part can also be asked for alone, such as
//! `ENGINEHOOK_CSM_NO_HALFRES=1` for the half-resolution refusal.

use std::cell::Cell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering};

const CSM_RES_TABLE_RVA: usize = 0x063D_EFF8;
const CSM_RES_TABLE_STOCK: [u8; 16] = [
    0x00, 0x06, 0x00, 0x00, // low    = 1536
    0x00, 0x05, 0x00, 0x00, // medium = 1280
    0x00, 0x08, 0x00, 0x00, // high   = 2048
    0x00, 0x10, 0x00, 0x00, // ultra  = 4096
];

const CSM_RES_RVA: usize = 0x01CE_8BB0;
const CSM_RES_ENTRY: [u8; 7] = [0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x20];
const CSM_HIGH: u32 = 2;
const CSM_HIGH_STOCK: u32 = 2048;

const CSM_PSSM_RVA: usize = 0x00CC_1690;
const CSM_PSSM_ENTRY: [u8; 12] = [
    0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xC8, 0x01, 0x00, 0x00,
];
const CSM_SPLITS_RVA: usize = 0x084D_DB40;

const CSM_HALFRES_RVA: usize = 0x0328_2450;
const CSM_HALFRES_ENTRY: [u8; 6] = [0x56, 0x57, 0x48, 0x83, 0xEC, 0x58];

/// `call 0x002EE0F0` at `+0x0098142E`: the one request of the bubble for
/// cascade 0 (the lamps' requests use other call sites).
const CSM_TIGHT_C0_CALL_RVA: usize = 0x0098_142E;

const LOCAL_RES_TABLE_RVA: usize = 0x063D_EF88;
const LOCAL_RES_TABLE_STOCK: [u8; 16] = [
    0x80, 0x01, 0x00, 0x00, // low    = 384
    0x00, 0x02, 0x00, 0x00, // medium = 512
    0x00, 0x02, 0x00, 0x00, // high   = 512
    0x00, 0x04, 0x00, 0x00, // ultra  = 1024
];

const LOCAL_BUBBLE_SPHERE_RVA: usize = 0x002E_E0F0;
const LOCAL_BUBBLE_SPHERE_ENTRY: [u8; 10] = [0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xE0, 0x00, 0x00, 0x00];
const LOCAL_BUBBLE_RATIO_GLOBAL_RVA: usize = 0x0849_C024;

const LOCAL_NO_DEMOTE_RVA: usize = 0x0151_9270;
const LOCAL_NO_DEMOTE_STOCK: [u8; 3] = [0x0F, 0x45, 0xCA];
const LOCAL_NO_DEMOTE_NOP: [u8; 3] = [0x90, 0x90, 0x90];

const LOCAL_TIER_RVA: usize = 0x0011_7AB0;
const LOCAL_TIER_ENTRY: [u8; 10] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x30];

thread_local! {
    /// The bubble is being asked for by cascade 0, not by a lamp.
    static FOR_C0: Cell<bool> = const { Cell::new(false) };
}

static CSM_BASE: AtomicUsize = AtomicUsize::new(0);
static CSM_PSSM_ORIG: AtomicUsize = AtomicUsize::new(0);
static CSM_LAMBDA_BITS: AtomicU32 = AtomicU32::new(0);
static CSM_LAMBDA_BOUNDED: AtomicBool = AtomicBool::new(false);
static CSM_HIGH_RES: AtomicU32 = AtomicU32::new(CSM_HIGH_STOCK);
static CSM_GAIN_BITS: AtomicU32 = AtomicU32::new(0);
static CSM_RES_ORIG: AtomicUsize = AtomicUsize::new(0);
static CSM_FRUSTUM: AtomicU8 = AtomicU8::new(Frustum::Stock as u8);
static CSM_LAST_STOCK_LAMBDA: AtomicU32 = AtomicU32::new(u32::MAX);
static CSM_LAST_ACTIVE_LAMBDA: AtomicU32 = AtomicU32::new(u32::MAX);
static CSM_LAST_C0_HALF_M: AtomicU32 = AtomicU32::new(u32::MAX);
static CSM_LOG_COUNT: AtomicU32 = AtomicU32::new(0);
static CSM_HALFRES_ORIG: AtomicUsize = AtomicUsize::new(0);
static CSM_HALFRES_BLOCKED: AtomicU64 = AtomicU64::new(0);
static LOCAL_TIER_ORIG: AtomicUsize = AtomicUsize::new(0);
static LOCAL_TIER_BOOST_BITS: AtomicU32 = AtomicU32::new(0);
static LOCAL_TIER_BOOSTED: AtomicU64 = AtomicU64::new(0);
static LOCAL_BUBBLE_SPHERE_ORIG: AtomicUsize = AtomicUsize::new(0);
static LOCAL_BUBBLE_SCALE_BITS: AtomicU32 = AtomicU32::new(0);
static LOCAL_BUBBLE_LAST_SCALE_BITS: AtomicU32 = AtomicU32::new(u32::MAX);

/// Whether cascade 0 covers its whole part of the view instead of the title's
/// small ball around the player.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(u8)]
enum Frustum {
    #[default]
    Stock,
    /// Only where a larger map makes up for it.
    WhenLarger,
    Always,
}

impl Frustum {
    fn full(mode: u8, gain: f32) -> bool {
        mode == Frustum::Always as u8 || mode == Frustum::WhenLarger as u8 && gain > 1.0
    }
}

#[derive(Debug, Default, PartialEq)]
struct Plan {
    csm_res: Option<u32>,
    csm_lambda: Option<f32>,
    lambda_bounded: bool,
    no_halfres: bool,
    full_frustum: Frustum,
    local_res: Option<u32>,
    local_no_demote: bool,
    local_tier_boost: Option<f32>,
    local_bubble_scale: Option<f32>,
}

impl Plan {
    fn from_env<F: Fn(&str) -> Option<String>>(get: F) -> Self {
        let preset = parse_bool(get("ENGINEHOOK_SHADOW_FIX").as_deref()).unwrap_or(false);
        let keep_density = parse_bool(get("ENGINEHOOK_CSM_KEEP_DENSITY").as_deref()).unwrap_or(true);
        let named_lambda = parse_csm_lambda(get("ENGINEHOOK_CSM_LAMBDA").as_deref()).is_some();
        let full_frustum = match parse_bool(get("ENGINEHOOK_CSM_FULL_FRUSTUM").as_deref()) {
            Some(true) => Frustum::Always,
            Some(false) => Frustum::Stock,
            None if !preset => Frustum::Stock,
            None if keep_density => Frustum::WhenLarger,
            None => Frustum::Always,
        };
        Self {
            csm_res: resolve_opt(get("ENGINEHOOK_CSM_RES").as_deref(), parse_csm_res, preset.then_some(3072)),
            csm_lambda: resolve_opt(get("ENGINEHOOK_CSM_LAMBDA").as_deref(), parse_csm_lambda, preset.then_some(0.78)),
            lambda_bounded: preset && keep_density && !named_lambda,
            no_halfres: parse_bool(get("ENGINEHOOK_CSM_NO_HALFRES").as_deref()).unwrap_or(preset),
            full_frustum,
            local_res: resolve_opt(get("ENGINEHOOK_LOCAL_RES").as_deref(), parse_local_shadow_res, preset.then_some(1024)),
            local_no_demote: parse_bool(get("ENGINEHOOK_LOCAL_NO_DEMOTE").as_deref()).unwrap_or(preset),
            local_tier_boost: resolve_opt(
                get("ENGINEHOOK_LOCAL_TIER_BOOST").as_deref(),
                parse_local_tier_boost,
                preset.then_some(2.5),
            ),
            local_bubble_scale: resolve_opt(
                get("ENGINEHOOK_LOCAL_BUBBLE_SCALE").as_deref(),
                parse_local_bubble_scale,
                preset.then_some(2.50),
            ),
        }
    }

    fn is_empty(&self) -> bool {
        self.csm_res.is_none()
            && self.csm_lambda.is_none()
            && !self.no_halfres
            && self.full_frustum == Frustum::Stock
            && self.local_res.is_none()
            && !self.local_no_demote
            && self.local_tier_boost.is_none()
            && self.local_bubble_scale.is_none()
    }
}

fn is_off_token(trimmed: &str) -> bool {
    matches!(trimmed.to_ascii_lowercase().as_str(), "0" | "off" | "stock" | "false" | "no")
}

fn resolve_opt<T, P: Fn(Option<&str>) -> Option<T>>(raw: Option<&str>, parse: P, default: Option<T>) -> Option<T> {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        None => default,
        Some(trimmed) if is_off_token(trimmed) => None,
        Some(trimmed) => parse(Some(trimmed)).or(default),
    }
}

fn parse_bool(value: Option<&str>) -> Option<bool> {
    let trimmed = value?.trim();
    if trimmed.is_empty() {
        return None;
    }
    match trimmed.to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "stock" | "false" | "no" => Some(false),
        _ => None,
    }
}

fn parse_csm_res(value: Option<&str>) -> Option<u32> {
    let trimmed = value?.trim();
    if trimmed.is_empty() || is_off_token(trimmed) {
        return None;
    }
    match trimmed.parse::<u32>() {
        Ok(res) if (1024..=4096).contains(&res) && res % 256 == 0 => Some(res),
        _ => {
            tracing::warn!(value = trimmed, "shadow tuning: CSM resolution should be a multiple of 256 in 1024..=4096; keeping default");
            None
        }
    }
}

fn parse_local_shadow_res(value: Option<&str>) -> Option<u32> {
    let trimmed = value?.trim();
    if trimmed.is_empty() || is_off_token(trimmed) {
        return None;
    }
    match trimmed.parse::<u32>() {
        Ok(res) if (256..=1024).contains(&res) && res % 128 == 0 => Some(res),
        _ => {
            tracing::warn!(value = trimmed, "shadow tuning: local shadow resolution should be a multiple of 128 in 256..=1024; keeping default");
            None
        }
    }
}

fn parse_local_bubble_scale(value: Option<&str>) -> Option<f32> {
    let trimmed = value?.trim();
    if trimmed.is_empty() || is_off_token(trimmed) {
        return None;
    }
    match trimmed.parse::<f32>() {
        Ok(scale) if scale.is_finite() && (1.0..=6.0).contains(&scale) => Some(scale),
        _ => {
            tracing::warn!(value = trimmed, "shadow tuning: local bubble scale should be in 1.0..=6.0; keeping default");
            None
        }
    }
}

fn parse_local_tier_boost(value: Option<&str>) -> Option<f32> {
    let trimmed = value?.trim();
    if trimmed.is_empty() || is_off_token(trimmed) {
        return None;
    }
    match trimmed.parse::<f32>() {
        Ok(boost) if boost.is_finite() && (1.0..=10.0).contains(&boost) => Some(boost),
        _ => {
            tracing::warn!(value = trimmed, "shadow tuning: local tier boost should be in 1.0..=10.0; keeping default");
            None
        }
    }
}

fn parse_csm_lambda(value: Option<&str>) -> Option<f32> {
    let trimmed = value?.trim();
    if trimmed.is_empty() || is_off_token(trimmed) {
        return None;
    }
    match trimmed.parse::<f32>() {
        Ok(lambda) if lambda.is_finite() && (0.10..=0.99).contains(&lambda) => Some(lambda),
        _ => {
            tracing::warn!(value = trimmed, "shadow tuning: CSM lambda should be in 0.10..=0.99; keeping default");
            None
        }
    }
}

/// How much larger than the title's own the map of `quality` is (only High's
/// is changed).
fn gain_of(quality: u32, high: u32) -> f32 {
    if quality == CSM_HIGH { high as f32 / CSM_HIGH_STOCK as f32 } else { 1.0 }
}

fn gain() -> f32 {
    f32::from_bits(CSM_GAIN_BITS.load(Ordering::Relaxed))
}

/// The lambda for the title's `stock` where `target` is asked for, keeping
/// each cascade's texel density no coarser than the title's on `gain` times
/// as many texels.
fn lambda_for(stock: f32, target: f32, bounded: bool, gain: f32) -> f32 {
    if !(stock > 0.0 && (0.10..=0.99).contains(&target)) {
        return stock;
    }
    if !bounded {
        return target;
    }
    if gain > 1.0 { target.max(1.0 - gain * (1.0 - stock)) } else { stock }
}

fn entry_matches(target: usize, expected: &[u8]) -> bool {
    // SAFETY: target is inside the mapped title image; the caller checked the
    // image identity before calling install.
    let actual = unsafe { std::slice::from_raw_parts(target as *const u8, expected.len()) };
    actual == expected
}

/// A setting read from `ENGINEHOOK_*`, falling back to the matching `LARP_*`
/// name used by Tequila.
fn setting(enginehook_name: &str) -> Option<String> {
    if let Ok(value) = std::env::var(enginehook_name) {
        return Some(value);
    }
    enginehook_name
        .strip_prefix("ENGINEHOOK_")
        .and_then(|rest| std::env::var(format!("LARP_{rest}")).ok())
}

extern "system" fn csm_res_detour(out: *mut [u32; 2], quality: u32, clamp: u32, half: u8, out_bias: *mut u32) {
    type Original = extern "system" fn(*mut [u32; 2], u32, u32, u8, *mut u32);
    // SAFETY: install stored the trampoline with this exact Win64 ABI.
    let original: Original = unsafe { std::mem::transmute(CSM_RES_ORIG.load(Ordering::Acquire)) };
    original(out, quality, clamp, half, out_bias);
    if half == 0 && !out_bias.is_null() {
        let gain = gain_of(quality, CSM_HIGH_RES.load(Ordering::Relaxed));
        if CSM_GAIN_BITS.swap(gain.to_bits(), Ordering::Relaxed) != gain.to_bits() {
            tracing::info!(quality, gain, "shadow tuning: sun shadow map made");
        }
    }
}

extern "system" fn csm_no_halfres_detour(mgr: *const c_void) -> u8 {
    type Original = extern "system" fn(*const c_void) -> u8;
    // SAFETY: install stored the trampoline with this exact Win64 ABI.
    let original: Original = unsafe { std::mem::transmute(CSM_HALFRES_ORIG.load(Ordering::Acquire)) };
    let stock = original(mgr);
    if stock != 0 {
        let count = CSM_HALFRES_BLOCKED.fetch_add(1, Ordering::Relaxed) + 1;
        if count == 1 || count == 60 || count % 600 == 0 {
            tracing::info!(blocked_frames = count, "shadow tuning: blocked dynamic half-resolution sun shadow fallback");
        }
    }
    0
}

extern "system" fn local_bubble_sphere_detour(out_sphere: *mut [f32; 4], arg1: f32, arg2: f32) -> u8 {
    type Original = extern "system" fn(*mut [f32; 4], f32, f32) -> u8;
    // SAFETY: install stored the trampoline with this exact Win64 ABI.
    let original: Original = unsafe { std::mem::transmute(LOCAL_BUBBLE_SPHERE_ORIG.load(Ordering::Acquire)) };
    if FOR_C0.replace(false) {
        // A scaled ball for cascade 0 would make its shadows blocky; either
        // extend it to the frustum or leave the title's ball alone.
        return if Frustum::full(CSM_FRUSTUM.load(Ordering::Relaxed), gain()) {
            0
        } else {
            original(out_sphere, arg1, arg2)
        };
    }
    let ok = original(out_sphere, arg1, arg2);
    if LOCAL_BUBBLE_SCALE_BITS.load(Ordering::Relaxed) == 0 {
        return ok;
    }
    if ok != 0 && !out_sphere.is_null() {
        let scale = f32::from_bits(LOCAL_BUBBLE_SCALE_BITS.load(Ordering::Relaxed));
        let effective = if scale > 1.0 && scale.is_finite() { scale } else { 1.0 };
        let prev_bits = LOCAL_BUBBLE_LAST_SCALE_BITS.swap(effective.to_bits(), Ordering::Relaxed);
        let base = CSM_BASE.load(Ordering::Acquire);
        if prev_bits != effective.to_bits() && base != 0 {
            let ratio = 2.25f32 * effective;
            // SAFETY: 0x0849C024 is the title's writable keep-alive ratio float.
            unsafe {
                std::ptr::write_unaligned((base + LOCAL_BUBBLE_RATIO_GLOBAL_RVA) as *mut f32, ratio);
            }
        }
        // SAFETY: out_sphere is the title's live 16-byte sphere (x, y, z, radius).
        let sphere = unsafe { &mut *out_sphere };
        let stock_r = sphere[3];
        if effective > 1.0 && stock_r > 0.0 && stock_r.is_finite() {
            sphere[3] = stock_r * effective;
        }
        if prev_bits != effective.to_bits() && stock_r > 0.0 && stock_r.is_finite() {
            tracing::info!(
                stock_radius = stock_r,
                scaled_radius = sphere[3],
                scale = effective,
                ratio = 2.25f32 * effective,
                "shadow tuning: local shadow bubble radius updated"
            );
        }
    }
    ok
}

/// Enters through the title's cascade-0 call site, marks this thread's request
/// as cascade 0's, and forwards through the bubble hook (which clears it).
extern "system" fn c0_asks(out_sphere: *mut [f32; 4], arg1: f32, arg2: f32) -> u8 {
    FOR_C0.with(|flag| flag.set(true));
    local_bubble_sphere_detour(out_sphere, arg1, arg2)
}

extern "system" fn local_tier_boost_detour(reserved: u32, score: f32, flags: u32, force: u8) -> u8 {
    type Original = extern "system" fn(u32, f32, u32, u8) -> u8;
    // SAFETY: install stored the trampoline with this exact Win64 ABI.
    let original: Original = unsafe { std::mem::transmute(LOCAL_TIER_ORIG.load(Ordering::Acquire)) };
    let boost = f32::from_bits(LOCAL_TIER_BOOST_BITS.load(Ordering::Relaxed));
    let boosted = if score > 0.0 { score * boost } else { score };
    let tier = original(reserved, boosted, flags, force);
    if score > 0.0 && score <= 0.75 && boosted > 0.75 && tier == 3 {
        let count = LOCAL_TIER_BOOSTED.fetch_add(1, Ordering::Relaxed) + 1;
        if count == 1 || count == 120 || count % 3600 == 0 {
            tracing::info!(
                boosted_lights = count,
                stock_score = score,
                boosted_score = boosted,
                "shadow tuning: promoted local shadow light to Tier 3"
            );
        }
    }
    tier
}

extern "system" fn csm_pssm_detour(stock_lambda: f32) {
    type Original = extern "system" fn(f32);
    // SAFETY: install stored the trampoline with this exact Win64 ABI.
    let original: Original = unsafe { std::mem::transmute(CSM_PSSM_ORIG.load(Ordering::Acquire)) };
    let target = f32::from_bits(CSM_LAMBDA_BITS.load(Ordering::Relaxed));
    let active_lambda = lambda_for(stock_lambda, target, CSM_LAMBDA_BOUNDED.load(Ordering::Relaxed), gain());
    original(active_lambda);
    let base = CSM_BASE.load(Ordering::Acquire);
    if base != 0 {
        // SAFETY: CSM_SPLITS_RVA holds the five live f32 cascade splits just written.
        let splits: [f32; 5] = unsafe { std::ptr::read_unaligned((base + CSM_SPLITS_RVA) as *const [f32; 5]) };
        let c0_bucket = (splits[1].max(0.0) * 2.0) as u32;
        let prev_lambda = CSM_LAST_STOCK_LAMBDA.swap(stock_lambda.to_bits(), Ordering::Relaxed);
        let prev_active = CSM_LAST_ACTIVE_LAMBDA.swap(active_lambda.to_bits(), Ordering::Relaxed);
        let prev_c0 = CSM_LAST_C0_HALF_M.swap(c0_bucket, Ordering::Relaxed);
        if (prev_lambda != stock_lambda.to_bits() || prev_active != active_lambda.to_bits() || prev_c0 != c0_bucket)
            && CSM_LOG_COUNT.fetch_add(1, Ordering::Relaxed) < 64
        {
            tracing::info!(
                stock_lambda,
                active_lambda,
                near = splits[0],
                c0 = splits[1],
                c1 = splits[2],
                c2 = splits[3],
                c3 = splits[4],
                "shadow tuning: CSM cascade splits updated"
            );
        }
    }
}

/// Installs the shadow tuning hooks and table patches before the title runs.
///
/// # Safety
/// The verified title image is mapped at `image_base` and nothing of it has
/// run yet.
pub unsafe fn install(image_base: usize) {
    let plan = Plan::from_env(setting);
    if plan.is_empty() {
        tracing::info!("shadow tuning: off");
        return;
    }
    CSM_BASE.store(image_base, Ordering::Release);

    if let Some(res) = plan.csm_res {
        let mut patched = CSM_RES_TABLE_STOCK;
        patched[8..12].copy_from_slice(&res.to_le_bytes());
        // SAFETY: verified 16-byte .rdata table; patch_data compares before writing.
        match unsafe { enginehook_seam::patch_data(image_base + CSM_RES_TABLE_RVA, &CSM_RES_TABLE_STOCK, &patched) } {
            Ok(()) => {
                CSM_HIGH_RES.store(res, Ordering::Release);
                tracing::info!("shadow tuning: sun shadow high resolution patched: 2048 -> {res} ({res}x{})", res * 4);
            }
            Err(error) => tracing::warn!(%error, "shadow tuning: could not patch the sun shadow resolution table"),
        }
        // Track which quality's map is actually being made, so lambda and the
        // frustum choice know the real texel gain of the current map.
        let target = image_base + CSM_RES_RVA;
        if !entry_matches(target, &CSM_RES_ENTRY) {
            CSM_GAIN_BITS.store(1.0f32.to_bits(), Ordering::Release);
            tracing::warn!("shadow tuning: shadow map size function does not match this title build; density kept at stock");
        } else {
            // SAFETY: verified 7-byte prologue without RIP-relative operands,
            // installed before the title runs.
            match unsafe {
                enginehook_seam::detour(
                    target,
                    &CSM_RES_ENTRY,
                    &[],
                    csm_res_detour as *const () as usize,
                    &CSM_RES_ORIG,
                )
            } {
                Ok(()) => tracing::info!("shadow tuning: shadow map size hook installed"),
                Err(error) => {
                    CSM_GAIN_BITS.store(1.0f32.to_bits(), Ordering::Release);
                    tracing::warn!(%error, "shadow tuning: could not install the shadow map size hook; density kept at stock");
                }
            }
        }
    } else {
        CSM_GAIN_BITS.store(1.0f32.to_bits(), Ordering::Release);
    }

    if let Some(lambda) = plan.csm_lambda {
        let target = image_base + CSM_PSSM_RVA;
        if !entry_matches(target, &CSM_PSSM_ENTRY) {
            tracing::warn!("shadow tuning: CSM split function does not match this title build; lambda left stock");
        } else {
            CSM_LAMBDA_BOUNDED.store(plan.lambda_bounded, Ordering::Release);
            CSM_LAMBDA_BITS.store(lambda.to_bits(), Ordering::Release);
            // SAFETY: verified 12-byte prologue without RIP-relative operands,
            // installed before the title runs.
            match unsafe {
                enginehook_seam::detour(
                    target,
                    &CSM_PSSM_ENTRY,
                    &[],
                    csm_pssm_detour as *const () as usize,
                    &CSM_PSSM_ORIG,
                )
            } {
                Ok(()) => tracing::info!(lambda, "shadow tuning: CSM PSSM lambda hook installed"),
                Err(error) => tracing::warn!(%error, "shadow tuning: could not install the CSM PSSM lambda hook"),
            }
        }
    }

    if plan.no_halfres {
        let target = image_base + CSM_HALFRES_RVA;
        if !entry_matches(target, &CSM_HALFRES_ENTRY) {
            tracing::warn!("shadow tuning: CSM half-resolution function does not match this title build; left unchanged");
        } else {
            // SAFETY: verified 6-byte prologue without RIP-relative operands,
            // installed before the title runs.
            match unsafe {
                enginehook_seam::detour(
                    target,
                    &CSM_HALFRES_ENTRY,
                    &[],
                    csm_no_halfres_detour as *const () as usize,
                    &CSM_HALFRES_ORIG,
                )
            } {
                Ok(()) => tracing::info!("shadow tuning: CSM dynamic half-resolution fallback disabled"),
                Err(error) => tracing::warn!(%error, "shadow tuning: could not disable the CSM half-resolution fallback"),
            }
        }
    }

    if plan.local_no_demote {
        let target = image_base + LOCAL_NO_DEMOTE_RVA;
        // SAFETY: verified 3-byte cmovne; patch compares before writing.
        match unsafe { enginehook_seam::patch(target, &LOCAL_NO_DEMOTE_STOCK, &LOCAL_NO_DEMOTE_NOP) } {
            Ok(()) => tracing::info!("shadow tuning: local shadow Tier 3 -> Tier 2 bubble demotion disabled"),
            Err(error) => tracing::warn!(%error, "shadow tuning: could not disable local shadow tier demotion"),
        }
    }

    if let Some(boost) = plan.local_tier_boost {
        let target = image_base + LOCAL_TIER_RVA;
        if !entry_matches(target, &LOCAL_TIER_ENTRY) {
            tracing::warn!("shadow tuning: local shadow tier function does not match this title build; boost left stock");
        } else {
            LOCAL_TIER_BOOST_BITS.store(boost.to_bits(), Ordering::Release);
            // SAFETY: verified 10-byte prologue without RIP-relative operands,
            // installed before the title runs.
            match unsafe {
                enginehook_seam::detour(
                    target,
                    &LOCAL_TIER_ENTRY,
                    &[],
                    local_tier_boost_detour as *const () as usize,
                    &LOCAL_TIER_ORIG,
                )
            } {
                Ok(()) => tracing::info!(boost, "shadow tuning: local shadow tier boost hook installed"),
                Err(error) => tracing::warn!(%error, "shadow tuning: could not install the local shadow tier boost hook"),
            }
        }
    }

    if plan.full_frustum != Frustum::Stock || plan.local_bubble_scale.is_some() {
        // SAFETY: installs the bubble hook and the cascade-0 request marker
        // before the title runs, after checking their bytes.
        unsafe { install_bubble(image_base, &plan) };
    }

    if let Some(local_res) = plan.local_res {
        let mut patched = LOCAL_RES_TABLE_STOCK;
        patched[4..8].copy_from_slice(&local_res.to_le_bytes());
        patched[8..12].copy_from_slice(&local_res.to_le_bytes());
        // SAFETY: verified 16-byte .rdata table; patch_data compares before writing.
        match unsafe { enginehook_seam::patch_data(image_base + LOCAL_RES_TABLE_RVA, &LOCAL_RES_TABLE_STOCK, &patched) } {
            Ok(()) => tracing::info!(
                "shadow tuning: local shadow medium/high base resolution patched: 512 -> {local_res} (tiers: {}/{local_res}/{}/{})",
                local_res * 2,
                local_res / 2,
                local_res / 4
            ),
            Err(error) => tracing::warn!(%error, "shadow tuning: could not patch the local shadow resolution table"),
        }
    }
}

/// The bubble has two uses: the lamps' shadows and cascade 0. The cascade-0
/// call site is redirected to [`c0_asks`], which marks the thread's request so
/// the bubble hook scales only lamp bubbles and leaves or extends cascade 0.
unsafe fn install_bubble(image_base: usize, plan: &Plan) {
    let bubble = image_base + LOCAL_BUBBLE_SPHERE_RVA;
    if !entry_matches(bubble, &LOCAL_BUBBLE_SPHERE_ENTRY) {
        tracing::warn!("shadow tuning: shadow bubble function does not match this title build; bubble left stock");
        return;
    }
    // SAFETY: verified 10-byte prologue without RIP-relative operands.
    if let Err(error) = unsafe {
        enginehook_seam::detour(
            bubble,
            &LOCAL_BUBBLE_SPHERE_ENTRY,
            &[],
            local_bubble_sphere_detour as *const () as usize,
            &LOCAL_BUBBLE_SPHERE_ORIG,
        )
    } {
        tracing::warn!(%error, "shadow tuning: could not install the shadow bubble hook; bubble left stock");
        return;
    }

    let full = plan.full_frustum;
    let scale = plan.local_bubble_scale;
    let call = image_base + CSM_TIGHT_C0_CALL_RVA;
    let expected_rel = i32::try_from(bubble as i64 - (call + 5) as i64).ok();
    // SAFETY: call site bytes of the verified call instruction, read before
    // the title runs.
    let actual = unsafe { std::slice::from_raw_parts(call as *const u8, 5) };
    let expected = expected_rel.map(|rel| [0xE8, rel as u8, (rel >> 8) as u8, (rel >> 16) as u8, (rel >> 24) as u8]);
    if expected != Some([actual[0], actual[1], actual[2], actual[3], actual[4]]) {
        tracing::warn!("shadow tuning: cascade-0 bubble call site does not match this title build; bubble scaling left off");
        return;
    }
    // A small relay within reach of the title's call site loads the absolute
    // address of c0_asks and jumps there (clobbers only the return register).
    let mut relay = [0u8; 12];
    relay[0] = 0x48;
    relay[1] = 0xB8;
    relay[2..10].copy_from_slice(&(c0_asks as *const () as usize as u64).to_le_bytes());
    relay[10] = 0xFF;
    relay[11] = 0xE0;
    // place_code allocates executable memory within rel32 of `bubble`.
    let relay_at = match enginehook_seam::place_code(bubble, &relay) {
        Ok(at) => at,
        Err(error) => {
            tracing::warn!(%error, "shadow tuning: no code relay near the bubble function; bubble scaling left off");
            return;
        }
    };
    let rel = match i32::try_from(relay_at as i64 - (call + 5) as i64) {
        Ok(rel) => rel,
        Err(_) => {
            tracing::warn!("shadow tuning: bubble relay out of call range; bubble scaling left off");
            return;
        }
    };
    let replacement = [0xE8, rel as u8, (rel >> 8) as u8, (rel >> 16) as u8, (rel >> 24) as u8];
    // SAFETY: verified 5-byte call instruction; patch compares before writing.
    if let Err(error) = unsafe { enginehook_seam::patch(call, actual, &replacement) } {
        tracing::warn!(%error, "shadow tuning: could not redirect the cascade-0 bubble call; bubble scaling left off");
        return;
    }
    CSM_FRUSTUM.store(full as u8, Ordering::Release);
    LOCAL_BUBBLE_SCALE_BITS.store(scale.map_or(0, f32::to_bits), Ordering::Release);
    tracing::info!(?scale, cascade_0 = ?full, "shadow tuning: shadow bubble hook and cascade-0 marker installed");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_parsers_validate_bounds() {
        assert_eq!(parse_csm_res(None), None);
        assert_eq!(parse_csm_res(Some("off")), None);
        assert_eq!(parse_csm_res(Some("2560")), Some(2560));
        assert_eq!(parse_csm_res(Some("3072")), Some(3072));
        assert_eq!(parse_csm_res(Some("3000")), None);
        assert_eq!(parse_csm_res(Some("8192")), None);

        assert_eq!(parse_local_shadow_res(None), None);
        assert_eq!(parse_local_shadow_res(Some("off")), None);
        assert_eq!(parse_local_shadow_res(Some("512")), Some(512));
        assert_eq!(parse_local_shadow_res(Some("768")), Some(768));
        assert_eq!(parse_local_shadow_res(Some("1024")), Some(1024));
        assert_eq!(parse_local_shadow_res(Some("600")), None);
        assert_eq!(parse_local_shadow_res(Some("2048")), None);

        assert_eq!(parse_local_tier_boost(None), None);
        assert_eq!(parse_local_tier_boost(Some("off")), None);
        assert_eq!(parse_local_tier_boost(Some("2.5")), Some(2.5));
        assert_eq!(parse_local_tier_boost(Some("0.5")), None);
        assert_eq!(parse_local_tier_boost(Some("20.0")), None);

        assert_eq!(parse_csm_lambda(None), None);
        assert_eq!(parse_csm_lambda(Some("stock")), None);
        assert_eq!(parse_csm_lambda(Some("0.78")), Some(0.78));
        assert_eq!(parse_csm_lambda(Some("0.01")), None);
        assert_eq!(parse_csm_lambda(Some("1.20")), None);
    }

    #[test]
    fn nothing_is_changed_until_the_preset_is_asked_for() {
        assert!(Plan::from_env(|_| None).is_empty());
        let plan = Plan::from_env(|key| (key == "ENGINEHOOK_SHADOW_FIX").then(|| "1".to_owned()));
        assert_eq!(plan.csm_res, Some(3072));
        assert_eq!(plan.csm_lambda, Some(0.78));
        assert!(plan.lambda_bounded);
        assert!(plan.no_halfres);
        assert_eq!(plan.full_frustum, Frustum::WhenLarger);
        assert_eq!(plan.local_res, Some(1024));
        assert!(plan.local_no_demote);
        assert_eq!(plan.local_tier_boost, Some(2.5));
        assert_eq!(plan.local_bubble_scale, Some(2.50));

        let one = Plan::from_env(|key| (key == "ENGINEHOOK_CSM_NO_HALFRES").then(|| "1".to_owned()));
        assert_eq!(one, Plan { no_halfres: true, ..Plan::default() }, "one part alone");
    }

    /// The splits the title makes from those it had, for the density test.
    fn splits(lambda: f32, before: [f32; 4]) -> [f32; 4] {
        let (near, far) = (0.05f32, before[3]);
        before.map(|s| s - lambda * (s - near * (far / near).powf((s - near) / (far - near))))
    }

    #[test]
    fn the_preset_makes_no_cascade_coarser_than_the_title_s() {
        let before = [51.6, 104.55, 146.8, 180.8];
        for (is, was) in splits(0.78, before).into_iter().zip([11.76, 27.45, 62.4, 180.8]) {
            assert!((is - was).abs() < 0.5, "{is} {was}");
        }
        let worst = |stock, lambda, gain: f32| {
            let pairs = splits(lambda, before).into_iter().zip(splits(stock, before));
            pairs.map(|(ours, title)| ours / title / gain).fold(0.0, f32::max)
        };
        assert!(worst(0.894, 0.78, 1.5) > 1.3 && worst(0.894, 0.78, 1.0) > 1.9);
        for stock in [0.6, 0.78, 0.85, 0.894, 0.95] {
            for quality in 0..4 {
                let gain = gain_of(quality, 3072);
                let lambda = lambda_for(stock, 0.78, true, gain);
                assert!(worst(stock, lambda, gain) <= 1.0001, "{stock} {quality} {lambda}");
                assert!(quality == CSM_HIGH || lambda == stock);
            }
        }
    }
}
