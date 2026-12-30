//! The present of a frame that more are generated to.
//!
//! Right before the `Present` Streamline is told the frame's constants and
//! given its depth, its motion and its picture without the interface; the call
//! then shows the generated frames and the title's own. The interface is on a
//! plane of its own in this title, so the picture without it is exact and the
//! interface stays still in the generated frames. With it goes how much of the
//! picture the interface covers, so that it is made apart from the scene (the
//! player's choice): without that a prompt the camera moves is smeared.
//!
//! A frame without inputs (the title skips its upscaler now and then) is shown
//! alone. Frame generation stays on through [`GRACE`] of them: switched off and
//! on again each time, it stops the game for a moment.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::{D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATES, ID3D12Resource};
use windows::core::Interface;

use super::camera::View;
use super::inputs::{self, Inputs, Set};
use super::numbers::mark;
use super::{GENERATION, SL, abi, chain_ready, said, token, wanted};

/// The state a picture without the interface rests in.
pub(crate) const BARE_REST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE;
/// Frames in a row without inputs that frame generation stays on through.
const GRACE: u32 = 8;
/// So many presents nothing Streamline was given goes.
const KEPT: usize = 8;
const VIEWPORT: u32 = 0;

/// One present, and what goes with it.
pub(crate) struct Showing {
    /// The frame's number ([`super::numbers`]).
    pub number: u64,
    pub inputs: Option<Inputs>,
    /// The picture without the interface, in [`BARE_REST`].
    pub bare: Option<ID3D12Resource>,
    /// How much of the shown picture an interface covers, in [`BARE_REST`].
    pub cover: Option<ID3D12Resource>,
    pub size: [u32; 2],
    pub buffers: u32,
}

type Given = (Option<Arc<Set>>, [Option<ID3D12Resource>; 2]);

struct State {
    /// Frames asked to each of the title's in the options last taken; 0: off.
    on: u32,
    /// The options last taken make the interface apart from the scene.
    apart: bool,
    /// Such options were refused once: not asked for again.
    refused: bool,
    /// Frames in a row without inputs.
    alone: u32,
    /// The view and the sizes of the last frame that had them.
    before: Option<View>,
    sizes: Option<[[u32; 2]; 3]>,
    /// What that frame was told, for one without inputs after it.
    last: Option<abi::Constants>,
    given: VecDeque<Given>,
    told: Option<Instant>,
}

// SAFETY: D3D12 resources are free-threaded.
unsafe impl Send for State {}

static STATE: Mutex<State> = Mutex::new(State { on: 0, apart: false, refused: false, alone: 0, before: None, sizes: None, last: None, given: VecDeque::new(), told: None });

/// The most frames the driver makes to each of the title's; 0: not said yet.
static MOST: AtomicU32 = AtomicU32::new(0);
static STATUS: AtomicU32 = AtomicU32::new(0);

/// Let the standard path handle startup or any non-OK generation status.
pub(super) fn pacing_ready() -> bool {
    OURS.load(Relaxed) >= 8 && STATUS.load(Relaxed) == 0
}
/// Presents with frame generation on, and all the frames shown for them.
static OURS: AtomicU64 = AtomicU64::new(0);
static ALL: AtomicU64 = AtomicU64::new(0);

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the options do after a frame. Pure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Next {
    /// Frames to ask for: 0 off.
    on: u32,
    alone: u32,
}

fn next(on: u32, alone: u32, tagged: bool, wanted: u32) -> Next {
    if wanted == 0 {
        Next { on: 0, alone: 0 }
    } else if tagged {
        Next { on: wanted, alone: 0 }
    } else {
        let alone = alone.saturating_add(1);
        Next { on: if alone <= GRACE { on } else { 0 }, alone }
    }
}

impl Showing {
    /// On the thread that presents, right before the call.
    pub(crate) fn before(&mut self) {
        mark(abi::RENDER_SUBMIT_END, self.number);
        if chain_ready() {
            self.offer();
        }
        mark(abi::PRESENT_START, self.number);
    }

    fn offer(&mut self) {
        let (Some(sl), Some(token)) = (SL.get(), token(self.number)) else { return };
        let mut state = state();
        let wanted = wanted();
        // A maker that works on the picture without the interface needs it with
        // every frame it is asked for.
        let inputs = self.inputs.take().filter(|_| wanted > 0 && self.bare.is_some());
        let viewport = abi::ViewportHandle::new(VIEWPORT);
        let tagged = match &inputs {
            Some(inputs) => match self.tag(sl, token, &viewport, inputs, &mut state) {
                Ok(()) => true,
                Err(why) => {
                    enginehook_telemetry::once! {
                        tracing::warn!("frame generation: {why}: such frames are shown alone (said once)");
                    }
                    false
                }
            },
            None => false,
        };
        if !tagged {
            super::adaptive::healthy(false);
            (state.before, state.sizes) = (None, None);
            if state.on != 0 {
                if let Some(mut last) = state.last {
                    last.reset = abi::TRUE;
                    // SAFETY: filled constants for this frame and viewport.
                    unsafe { (sl.set_constants)(&last, token, &viewport) };
                }
                // What was tagged before may no longer hold what it did.
                let tags = [abi::BUFFER_DEPTH, abi::BUFFER_MOTION_VECTORS, abi::BUFFER_HUDLESS_COLOR, abi::BUFFER_UI_ALPHA]
                    .map(|kind| abi::ResourceTag::new(std::ptr::null_mut(), kind, abi::VALID_UNTIL_PRESENT, abi::Extent::sized([0, 0])));
                // SAFETY: tags of nothing.
                unsafe { (sl.set_tag_for_frame)(token, &viewport, tags.as_ptr(), if state.apart { 4 } else { 3 }, std::ptr::null_mut()) };
            }
        }
        let next = next(state.on, state.alone, tagged, wanted);
        state.alone = next.alone;
        // A frame without inputs changes nothing: its cover is not there either.
        let apart = if tagged { self.cover.is_some() && !state.refused } else { state.apart };
        if next.on != state.on || (next.on != 0 && apart != state.apart) {
            self.switch(&viewport, next.on, apart, &mut state);
        }
        state.given.push_back((inputs.map(|inputs| inputs.set), [self.bare.take(), self.cover.take()]));
        while state.given.len() > KEPT {
            state.given.pop_front();
        }
        OURS.fetch_add(u64::from(state.on != 0), Relaxed);
    }

    /// The frame's constants and textures.
    fn tag(&self, sl: &super::Sl, token: *mut abi::FrameToken, viewport: &abi::ViewportHandle, inputs: &Inputs, state: &mut State) -> Result<(), String> {
        let request = &inputs.request;
        let sizes = [request.render, request.motion_size(), self.size];
        // Other sizes than the last frame's, or none before it: it starts anew.
        let reset = inputs.reset || state.before.is_none() || state.sizes != Some(sizes);
        let constants = request.constants(&inputs.view, state.before.as_ref().unwrap_or(&inputs.view), reset);
        // SAFETY: filled constants for this frame and viewport.
        said("slSetConstants", unsafe { (sl.set_constants)(&constants, token, viewport) })?;
        let mut depth = abi::Resource::texture(inputs.set.depth.as_raw(), inputs::REST.0 as u32);
        let mut motion = abi::Resource::texture(inputs.set.motion.as_raw(), inputs::REST.0 as u32);
        let mut bare = self.bare.as_ref().map(|bare| abi::Resource::texture(bare.as_raw(), BARE_REST.0 as u32));
        let bare = bare.as_mut().map_or(std::ptr::null_mut(), std::ptr::from_mut);
        let mut cover = self.cover.as_ref().map(|cover| abi::Resource::texture(cover.as_raw(), BARE_REST.0 as u32));
        let cover = cover.as_mut().map_or(std::ptr::null_mut(), std::ptr::from_mut);
        // Nothing is said of a cover that is not there, nor was before.
        let count = if cover.is_null() && !state.apart { 3 } else { 4 };
        let tags = [
            abi::ResourceTag::new(&mut depth, abi::BUFFER_DEPTH, abi::VALID_UNTIL_PRESENT, abi::Extent::sized(sizes[0])),
            abi::ResourceTag::new(&mut motion, abi::BUFFER_MOTION_VECTORS, abi::VALID_UNTIL_PRESENT, abi::Extent::sized(sizes[1])),
            abi::ResourceTag::new(bare, abi::BUFFER_HUDLESS_COLOR, abi::VALID_UNTIL_PRESENT, abi::Extent::sized(sizes[2])),
            abi::ResourceTag::new(cover, abi::BUFFER_UI_ALPHA, abi::VALID_UNTIL_PRESENT, abi::Extent::sized(sizes[2])),
        ];
        // SAFETY: live textures, in the states named when the present comes:
        // the lists that wrote them went to the queue before it.
        said("slSetTagForFrame", unsafe { (sl.set_tag_for_frame)(token, viewport, tags.as_ptr(), count, std::ptr::null_mut()) })?;
        enginehook_telemetry::once! {
            tracing::info!(render = ?sizes[0], motion = ?sizes[1], picture = ?sizes[2], camera = inputs.view.known, without_interface = !bare.is_null(), interface_cover = !cover.is_null(), "frame generation: the first frame with everything it needs");
        }
        (state.before, state.sizes, state.last) = (Some(inputs.view), Some(sizes), Some(constants));
        Ok(())
    }

    fn switch(&self, viewport: &abi::ViewportHandle, count: u32, mut apart: bool, state: &mut State) {
        let Some(generation) = GENERATION.get() else { return };
        let mut options = abi::DlssgOptions::new(if count > 0 { abi::DLSSG_ON } else { abi::DLSSG_OFF });
        options.flags = abi::DLSSG_RETAIN_RESOURCES_WHEN_OFF;
        options.num_back_buffers = self.buffers;
        options.enable_user_interface_recomposition = if count > 0 && apart { abi::TRUE } else { abi::FALSE };
        (options.color_width, options.color_height) = (self.size[0], self.size[1]);
        if count > 0 {
            let mut answer = abi::DlssgState::default();
            // SAFETY: a structure to fill, with the options it reads.
            let code = unsafe { (generation.state)(viewport, &mut answer, &options) };
            let most = if super::done(code) { answer.num_frames_to_generate_max.max(1) } else { 1 };
            MOST.store(most, Relaxed);
            options.num_frames_to_generate = count.min(most);
        }
        // SAFETY: filled options, on the thread that presents.
        let mut code = unsafe { (generation.set_options)(viewport, &options) };
        if count > 0 && apart && !super::done(code) {
            tracing::warn!(answer = abi::result_name(code), "frame generation: the interface cannot be made apart from the scene: as before");
            (state.refused, apart) = (true, false);
            options.enable_user_interface_recomposition = abi::FALSE;
            // SAFETY: as above.
            code = unsafe { (generation.set_options)(viewport, &options) };
        }
        let each = if count > 0 { options.num_frames_to_generate } else { 0 };
        tracing::info!(asked = count, generated_to_each = each, most = MOST.load(Relaxed), interface_apart = apart, answer = abi::result_name(code), "frame generation: switched");
        if super::done(code) {
            state.on = count;
            state.apart = apart;
        }
    }

    /// Right after the call.
    pub(crate) fn after(self) {
        mark(abi::PRESENT_END, self.number);
        let mut state = state();
        let Some(generation) = GENERATION.get().filter(|_| state.on != 0) else { super::adaptive::healthy(false); return };
        let mut answer = abi::DlssgState::default();
        // SAFETY: a structure to fill, no options.
        if !super::done(unsafe { (generation.state)(&abi::ViewportHandle::new(VIEWPORT), &mut answer, std::ptr::null()) }) {
            super::adaptive::healthy(false);
            return;
        }
        super::adaptive::healthy(state.on == 1 && state.alone == 0 && answer.status == 0);
        ALL.fetch_add(u64::from(answer.num_frames_actually_presented), Relaxed);
        if STATUS.swap(answer.status, Relaxed) != answer.status {
            tracing::warn!(
                status = format_args!("{:#x}", answer.status),
                "frame generation: the driver's status (0 fine, 1 picture too small, 2 Reflex not seen, 4 HDR format, 8 constants not valid, 16 back buffer index not asked)"
            );
        }
        if state.told.is_none_or(|told| told.elapsed() >= Duration::from_secs(60)) {
            state.told = Some(Instant::now());
            let (ours, all) = (OURS.load(Relaxed), ALL.load(Relaxed));
            tracing::info!(
                frames = ours,
                shown = all,
                for_one = format_args!("{:.2}", all as f64 / ours.max(1) as f64),
                without_inputs = inputs::WITHOUT.load(Relaxed),
                dlss_pictures = super::dlss::MADE.load(Relaxed),
                status = format_args!("{:#x}", answer.status),
                "frame generation: since the start"
            );
        }
    }
}

/// The swap chain's images are about to be made again: off until the next
/// frame with inputs (Streamline asks so).
pub(crate) fn resizing() {
    super::adaptive::healthy(false);
    let Some(generation) = GENERATION.get().filter(|_| chain_ready()) else { return };
    let mut state = state();
    (state.before, state.sizes) = (None, None);
    if std::mem::take(&mut state.on) != 0 {
        // SAFETY: filled options.
        unsafe { (generation.set_options)(&abi::ViewportHandle::new(VIEWPORT), &abi::DlssgOptions::new(abi::DLSSG_OFF)) };
    }
}

/// Whether frames are being generated.
pub fn generating() -> bool {
    chain_ready() && state().on != 0
}

/// The frames the window shows for one of the title's, by what the driver said
/// in about the last second; `None` while none are generated. For one caller,
/// who comes a few times a second.
pub fn shown_for_one() -> Option<f32> {
    static SEEN: Mutex<VecDeque<(Instant, u64, u64)>> = Mutex::new(VecDeque::new());
    let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    if !generating() {
        seen.clear();
        return None;
    }
    let now = (Instant::now(), OURS.load(Relaxed), ALL.load(Relaxed));
    seen.push_back(now);
    while seen.len() > 2 && now.0 - seen[1].0 >= Duration::from_secs(1) {
        seen.pop_front();
    }
    let (_, ours, all) = *seen.front()?;
    let of = now.1.checked_sub(ours).filter(|&n| n > 0)?;
    Some(now.2.saturating_sub(all) as f32 / of as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_few_frames_alone_do_not_switch_it_off() {
        let mut now = next(0, 0, true, 2);
        assert_eq!(now, Next { on: 2, alone: 0 });
        for alone in 1..=GRACE {
            now = next(now.on, now.alone, false, 2);
            assert_eq!(now, Next { on: 2, alone });
        }
        assert_eq!(next(now.on, now.alone, false, 2).on, 0, "a menu");
        assert_eq!(next(now.on, now.alone, true, 2), Next { on: 2, alone: 0 }, "and back at once");
    }

    #[test]
    fn the_players_choice_counts_at_once() {
        assert_eq!(next(2, 0, true, 0).on, 0);
        assert_eq!(next(2, 3, false, 0).on, 0);
        assert_eq!(next(1, 0, true, 3).on, 3);
        assert_eq!(next(0, 0, false, 2).on, 0, "never switched on by a frame without inputs");
    }
}
