//! Optional Streamline DLSS Ray Reconstruction. SR owns its original
//! viewports, FG owns zero, and RR has separate viewports and histories.
//! A request alone is never reported as active: only an accepted evaluation is.
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering::Relaxed};
use windows::Win32::Graphics::Direct3D12::{
    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE,
    ID3D12GraphicsCommandList,
};
use windows::core::Interface;

use super::{Sl, abi, camera::View, dlss::Request, function, guides, said};

const OFF: u8 = 0;
const WAITING: u8 = 1;
const UNAVAILABLE: u8 = 2;
const CAMERA: u8 = 3;
const GUIDES: u8 = 4;
const ACTIVE: u8 = 5;
const FAILED: u8 = 6;

static STATUS: AtomicU8 = AtomicU8::new(OFF);
static PLUGIN: AtomicBool = AtomicBool::new(false);
static OPTIONS: OnceLock<abi::SlDlssdSetOptions> = OnceLock::new();
static MADE: AtomicU64 = AtomicU64::new(0);
static MISSED: AtomicU64 = AtomicU64::new(0);

/// Refusals in a row, and when the last one was, in milliseconds of [`now`].
static REFUSED: AtomicU32 = AtomicU32::new(0);
static REFUSED_AT: AtomicU64 = AtomicU64::new(0);
/// So many in a row, and it is left alone for this launch.
const MOST_REFUSALS: u32 = 8;

/// How long after the last of so many refusals in a row it is tried again. One
/// picture can be refused in a load or while memory is short; that alone must
/// not cost the whole session.
fn rest(refused: u32) -> Option<u64> {
    match refused {
        0 => Some(0),
        1 => Some(2_000),
        2 => Some(5_000),
        3 => Some(15_000),
        n if n < MOST_REFUSALS => Some(60_000),
        _ => None,
    }
}

fn now() -> u64 {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

fn due(refused: u32, at: u64, now: u64) -> bool {
    rest(refused).is_some_and(|rest| now.saturating_sub(at) >= rest)
}

/// The model asked for, `sl::DLSSDPreset`'s number of it.
static PRESET: AtomicU32 = AtomicU32::new(abi::DLSSD_PRESET_F);

fn known(preset: u32) -> u32 {
    if (abi::DLSSD_PRESET_D..=abi::DLSSD_PRESET_F).contains(&preset) { preset } else { abi::DLSSD_PRESET_F }
}

/// The letter NVIDIA calls it by.
fn letter() -> char {
    char::from(b'A' + (PRESET.load(Relaxed) - 1) as u8)
}

/// Called from the launcher's settings snapshot before Streamline starts.
pub fn request_rr(enable: bool, preset: u32) {
    PRESET.store(known(preset), Relaxed);
    if enable {
        let _ = STATUS.compare_exchange(OFF, WAITING, Relaxed, Relaxed);
    }
}

/// Runtime status of this launch, independent of the preference for next launch.
pub fn rr_status() -> &'static str {
    match STATUS.load(Relaxed) {
        WAITING => "Waiting for Streamline",
        UNAVAILABLE => "RR runtime unavailable",
        CAMERA => "Waiting for camera",
        GUIDES => "Waiting for guides",
        ACTIVE => "Active",
        FAILED => "Fallback to DLSS SR",
        _ => "Off",
    }
}

/// The renderer can skip collecting the guides if the plugin cannot use them.
pub fn rr_ready() -> bool {
    OPTIONS.get().is_some() && (STATUS.load(Relaxed) != FAILED || due(REFUSED.load(Relaxed), REFUSED_AT.load(Relaxed), now()))
}

pub(super) fn requested_plugin() -> bool {
    PLUGIN.load(Relaxed)
}

pub(super) fn unavailable(why: &str) {
    if STATUS
        .compare_exchange(WAITING, UNAVAILABLE, Relaxed, Relaxed)
        .is_ok()
    {
        tracing::warn!(
            reason = why,
            "ray reconstruction: unavailable, using normal upscaling"
        );
    }
}

pub(super) fn include_plugin(dir: &Path) -> bool {
    if STATUS.load(Relaxed) != WAITING {
        return false;
    }
    for dll in ["sl.dlss_d.dll", "nvngx_dlssd.dll"] {
        if !dir.join(dll).is_file() {
            unavailable(dll);
            return false;
        }
    }
    PLUGIN.store(true, Relaxed);
    true
}

pub(super) fn attach(sl: &Sl, supported: bool) {
    if !supported {
        unavailable("adapter or driver does not support DLSS RR");
        return;
    }
    match function(sl, abi::FEATURE_DLSS_RR, c"slDLSSDSetOptions") {
        Ok(raw) if !raw.is_null() => {
            // SAFETY: this is the checked slDLSSDSetOptions export from sl_dlss_d.h.
            let set_options = unsafe {
                std::mem::transmute::<*mut std::ffi::c_void, abi::SlDlssdSetOptions>(raw)
            };
            let _ = OPTIONS.set(set_options);
            STATUS.store(CAMERA, Relaxed);
            tracing::info!(
                preset = %letter(),
                "ray reconstruction: requested, waiting for camera and material guides"
            );
        }
        Ok(_) => unavailable("null slDLSSDSetOptions"),
        Err(why) => unavailable(&why),
    }
}

/// The matching RR viewport is never used by DLSS SR or frame generation.
pub(super) fn viewport(id: u32) -> abi::ViewportHandle {
    abi::ViewportHandle::new(id + super::dlss::VIEWPORTS)
}

#[cfg(test)]
#[test]
fn only_the_presets_nvidia_still_has_are_asked_for() {
    assert_eq!([4, 5, 6].map(known), [4, 5, 6]);
    assert_eq!([0, 3, 7, 13].map(known), [abi::DLSSD_PRESET_F; 4]);
}

#[cfg(test)]
#[test]
fn one_refused_picture_does_not_cost_the_session() {
    assert!(!due(1, 10_000, 11_999) && due(1, 10_000, 12_000));
    assert!(!due(3, 0, 14_999) && due(3, 0, 15_000));
    assert!(due(MOST_REFUSALS - 1, 0, 60_000));
    assert!(!due(MOST_REFUSALS, 0, u64::MAX), "refused every time: left alone");
}

#[cfg(test)]
#[test]
fn reconstruction_viewports_are_distinct_from_sr_and_generation() {
    let count = super::dlss::VIEWPORTS;
    for sr in 1..=count {
        assert_eq!(viewport(sr).value, count + sr);
        assert!(viewport(sr).value > count);
    }
}

pub(super) unsafe fn free(sl: &Sl, id: u32) {
    if OPTIONS.get().is_some() {
        // SAFETY: the caller has drained all lists for this context.
        if let Err(why) = said("slFreeResources(RR)", unsafe {
            (sl.free_resources)(abi::FEATURE_DLSS_RR, &viewport(id))
        }) {
            tracing::debug!("ray reconstruction: {why}");
        }
        let _ = STATUS.compare_exchange(ACTIVE, CAMERA, Relaxed, Relaxed);
    }
}

fn waiting(reason: u8) -> bool {
    STATUS.store(reason, Relaxed);
    let count = MISSED.fetch_add(1, Relaxed) + 1;
    if count == 1 || count.is_multiple_of(1800) {
        tracing::info!(
            reason = rr_status(),
            missed = count,
            evaluated = MADE.load(Relaxed),
            "ray reconstruction: using DLSS SR"
        );
    }
    false
}

pub(super) struct Frame<'a> {
    pub list: &'a ID3D12GraphicsCommandList,
    pub number: u64,
    pub token: *const abi::FrameToken,
    pub request: &'a Request,
    pub view: &'a View,
    pub previous: Option<&'a View>,
    pub id: u32,
    pub hdr: bool,
    pub mode: u32,
    pub tags: &'a [abi::ResourceTag; 5],
}

impl Frame<'_> {
    /// # Safety
    /// Same lifetime and state requirements as Context::enlarge. Guide resources
    /// must be held by the renderer through completion of the recorded GPU work.
    pub(super) unsafe fn try_evaluate(&self, sl: &Sl) -> bool {
        let Some(set_options) = OPTIONS.get().filter(|_| rr_ready()) else {
            return false;
        };
        if !self.view.known {
            return waiting(CAMERA);
        }
        let request = self.request;
        let Some(decoded) = guides::decode(self.list, self.number, request, self.view) else {
            return waiting(GUIDES);
        };
        let (world_to_camera_view, camera_view_to_world) = self.view.reconstruction_transforms();
        let options = abi::DlssdOptions {
            base: abi::BaseStructure::new(abi::DLSSD_OPTIONS, 3),
            mode: self.mode,
            output_width: request.size[0],
            output_height: request.size[1],
            sharpness: 0.0,
            pre_exposure: if request.pre_exposure.is_finite() && request.pre_exposure > 0.0 {
                request.pre_exposure
            } else {
                1.0
            },
            exposure_scale: 1.0,
            color_buffers_hdr: abi::boolean(self.hdr),
            indicator_invert_axis_x: abi::FALSE,
            indicator_invert_axis_y: abi::FALSE,
            normal_roughness_mode: abi::DLSSD_NORMAL_ROUGHNESS_PACKED,
            world_to_camera_view,
            camera_view_to_world,
            alpha_upscaling_enabled: abi::FALSE,
            presets: [PRESET.load(Relaxed); 6],
        };
        let viewport = viewport(self.id);
        let constants = request.constants(
            self.view,
            self.previous.unwrap_or(self.view),
            super::raw::switched() || request.reset || self.previous.is_none(),
        );
        let mut distance = decoded.distance.as_ref().map(|r| {
            abi::Resource::texture(r.as_raw(), (D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE).0 as u32)
        });
        let distance = distance.as_mut().map(|resource| {
            abi::ResourceTag::new(resource, abi::BUFFER_SPECULAR_HIT_DISTANCE, abi::VALID_UNTIL_EVALUATE, abi::Extent::sized(request.render))
        });
        let state = (D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE
            | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE)
            .0 as u32;
        let mut resources = [
            &decoded.albedo,
            &decoded.specular,
            &decoded.normal_roughness,
        ]
        .map(|r| abi::Resource::texture(r.as_raw(), state));
        let kinds = [
            abi::BUFFER_ALBEDO,
            abi::BUFFER_SPECULAR_ALBEDO,
            abi::BUFFER_NORMAL_ROUGHNESS,
        ];
        let guides: [_; 3] = std::array::from_fn(|i| {
            abi::ResourceTag::new(
                &mut resources[i],
                kinds[i],
                abi::VALID_UNTIL_EVALUATE,
                abi::Extent::sized(request.render),
            )
        });
        let mut inputs = [std::ptr::null::<abi::BaseStructure>(); 10];
        inputs[0] = std::ptr::from_ref(&viewport).cast();
        let common = if request.exposure.is_some() { 5 } else { 4 };
        for (slot, tag) in inputs[1..]
            .iter_mut()
            .zip(self.tags[..common].iter().chain(guides.iter()).chain(distance.iter()))
        {
            *slot = std::ptr::from_ref(tag).cast();
        }
        let result = (|| {
            // SAFETY: registered feature pointer with ABI checked at compile time.
            said("slDLSSDSetOptions", unsafe {
                set_options(&viewport, &options)
            })?;
            // SAFETY: the token and matrices live through this call.
            said("slSetConstants(RR)", unsafe {
                (sl.set_constants)(&constants, self.token, &viewport)
            })?;
            // SAFETY: inputs and tags are stack resident until the call returns.
            said("slEvaluateFeature(RR)", unsafe {
                (sl.evaluate_feature)(
                    abi::FEATURE_DLSS_RR,
                    self.token,
                    inputs.as_ptr(),
                    (1 + common + guides.len() + usize::from(distance.is_some())) as u32,
                    self.list.as_raw(),
                )
            })
        })();
        if let Err(why) = result {
            let refused = REFUSED.fetch_add(1, Relaxed) + 1;
            REFUSED_AT.store(now(), Relaxed);
            STATUS.store(FAILED, Relaxed);
            match rest(refused) {
                Some(ms) => tracing::warn!(%why, refused, evaluated = MADE.load(Relaxed), "ray reconstruction: a picture was refused, DLSS SR until it is tried again in {} s", ms / 1000),
                None => tracing::warn!(%why, refused, "ray reconstruction: refused again and again, DLSS SR for the rest of this launch"),
            }
            return false;
        }
        STATUS.store(ACTIVE, Relaxed);
        if REFUSED.swap(0, Relaxed) > 0 {
            tracing::info!("ray reconstruction: active again");
        }
        let count = MADE.fetch_add(1, Relaxed) + 1;
        if count == 1 || count == 120 || count.is_multiple_of(120) {
            tracing::info!(preset = %letter(), evaluated = count, missed = MISSED.load(Relaxed), distances = distance.is_some(), render = ?request.render, output = ?request.size, "ray reconstruction: evaluated");
        }
        true
    }
}
