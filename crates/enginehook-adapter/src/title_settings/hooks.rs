//! The detour of the settings manager's update, of the boot graph's end, the
//! same work in a played frame, and the draw distance after the title's world
//! start.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, AtomicU32, AtomicUsize, Ordering};

use enginehook_contract::refusal::stop;
use enginehook_settings::hub;
use enginehook_settings::knobs::{KNOB_COUNT, KNOBS};
use enginehook_telemetry::count;

use super::decode::{Layout, chosen_scale, gate, request_copy};
use super::{NOT_INSTALLED, SEAM};

/// The engine's own update (the displaced entry), set by the detour.
pub static ORIGINAL_UPDATE: AtomicUsize = AtomicUsize::new(0);
/// The title's request function.
pub static REQUEST_AT: AtomicUsize = AtomicUsize::new(0);
/// The title's apply of a queued request, which its update calls.
pub static APPLY_AT: AtomicUsize = AtomicUsize::new(0);
/// The update thread's meeting with the render thread.
pub static MEETING_AT: AtomicUsize = AtomicUsize::new(0);
/// The title's one settings manager, as its update was given it.
static MANAGER: AtomicPtr<u8> = AtomicPtr::new(std::ptr::null_mut());
/// The boot graph's global.
pub static BOOT_GRAPH_AT: AtomicUsize = AtomicUsize::new(0);
/// The frame driver's two words of a loading picture, and the byte that lets
/// such a frame run the reset without the update thread.
pub static LOADING_AT: OnceLock<([usize; 2], usize)> = OnceLock::new();
/// The manager's layout.
pub static LAYOUT: OnceLock<Layout> = OnceLock::new();
/// The engine's own boot-graph end (the displaced entry), set by the detour.
pub static ORIGINAL_GRAPH_END: AtomicUsize = AtomicUsize::new(0);
/// The title's boot-graph end returned: the graph ran, was freed and its
/// global cleared.
static BOOT_GRAPH_ENDED: AtomicBool = AtomicBool::new(false);

/// The title's distance start, which the redirected call named.
pub static WORLD_START_AT: AtomicUsize = AtomicUsize::new(0);
/// The global the world's distances are scaled by.
pub static WORLD_SCALE_AT: AtomicUsize = AtomicUsize::new(0);

/// Stands at the one call of an engine function, the title's start of its
/// distance scales (at boot and at every world load): the start runs unchanged
/// and leaves 1.0; a draw distance the user chose is then put back, as the
/// title's own settings apply had put it there. Left to the title, nothing is
/// written. No argument; the caller reads no result.
pub extern "system" fn world_start() {
    let (start, scale) = (WORLD_START_AT.load(Ordering::Acquire), WORLD_SCALE_AT.load(Ordering::Acquire));
    if start == 0 || scale == 0 {
        stop(SEAM, NOT_INSTALLED);
    }
    // SAFETY: the function the redirected call named (row `world_start_call`).
    let engine: extern "system" fn() = unsafe { std::mem::transmute(start) };
    engine();
    // The start filled the title's distance table too.
    crate::title_distances::after_start();
    let Some(chosen) = chosen_scale(&hub::settings().title) else { return };
    // SAFETY: the title's own `f32` global, aligned (the plan proved both the
    // start's and the apply's store write it); the title stores it whole too.
    unsafe { AtomicU32::from_ptr(scale as *mut u32) }.store(chosen, Ordering::Relaxed);
    count!(super::WORLD_SCALES);
    tracing::info!(scale = f32::from_bits(chosen), "settings: the draw distance stands after the world's start");
}

/// Whether the title's boot graph ended: before it the title takes no request
/// of ours.
pub fn booted() -> bool {
    BOOT_GRAPH_ENDED.load(Ordering::Acquire)
}

/// Whether a frame reset asked now could run while the update thread works: a
/// loading picture stands, and its frames do not wait for that thread. A
/// request of ours stays with us meanwhile.
pub fn reset_unwaited() -> bool {
    let &(words, unwaited) = LOADING_AT.get().unwrap_or_else(|| stop(SEAM, NOT_INSTALLED));
    // SAFETY: two aligned words and a byte of the title's own frame driver,
    // which the title writes whole.
    unsafe {
        words.iter().any(|&word| AtomicUsize::from_ptr(word as *mut usize).load(Ordering::Relaxed) != 0)
            && AtomicU8::from_ptr(unwaited as *mut u8).load(Ordering::Relaxed) != 0
    }
}

#[cfg(test)]
pub(crate) static LOADING_FOR_TEST: ([AtomicUsize; 2], AtomicU8) = ([AtomicUsize::new(0), AtomicUsize::new(0)], AtomicU8::new(0));

#[cfg(test)]
pub(crate) fn boot_for_test(ended: bool) {
    let (words, unwaited) = &LOADING_FOR_TEST;
    LOADING_AT.get_or_init(|| ([words[0].as_ptr() as usize, words[1].as_ptr() as usize], unwaited.as_ptr() as usize));
    BOOT_GRAPH_ENDED.store(ended, Ordering::Release);
}

/// The engine's own end of the boot graph runs unchanged (drain, free, global
/// cleared), then the fact is kept. No argument, no result. The graph's global
/// is non-zero only inside its one caller, so the update cannot learn the end
/// by reading it.
pub extern "system" fn boot_graph_end() {
    let original = ORIGINAL_GRAPH_END.load(Ordering::Acquire);
    if original == 0 {
        stop(SEAM, NOT_INSTALLED);
    }
    // SAFETY: the detour stored the displaced entry plus the rest of the
    // function: the engine's own end, same signature.
    let engine: extern "system" fn() = unsafe { std::mem::transmute(original) };
    engine();
    BOOT_GRAPH_ENDED.store(true, Ordering::Release);
}

/// What of ours follows the title's settings: the menu (live levels, a waiting
/// request), the distances, the densities, the sharpening.
fn follow(manager: *mut u8) {
    if hub::title_request_waiting() || hub::wants_title_levels() {
        serve(manager);
    }
    crate::title_distances::update();
    crate::title_sharpening::update(manager);
}

/// The update thread has its frame ready and is about to meet the render
/// thread. The title calls its settings update while a loading picture stands
/// and not from here, so what the player changes in play is handed over here,
/// on the thread that update runs on. Then the meeting runs unchanged.
pub extern "system" fn play_frame(alone: u8) {
    let manager = MANAGER.load(Ordering::Relaxed);
    // Every way into the game passes a loading picture, so the update ran.
    if !manager.is_null() {
        follow(manager);
    }
    apply_and_meet(manager, alone);
}

/// The end of a played frame: a queued request is applied, then the meeting.
fn apply_and_meet(manager: *mut u8, alone: u8) {
    if !manager.is_null() {
        apply_queued(manager);
    }
    let meeting = MEETING_AT.load(Ordering::Relaxed);
    if meeting == 0 {
        stop(SEAM, NOT_INSTALLED);
    }
    // SAFETY: the function the redirected call named (row `play_frame_call`):
    // one byte argument, no result.
    let meeting: extern "system" fn(u8) = unsafe { std::mem::transmute(meeting) };
    meeting(alone);
}

/// The title's own two statements for a queued request: the apply, then the byte.
/// A parked one stays for the frame reset.
fn apply_queued(manager: *mut u8) {
    let Some(layout) = LAYOUT.get() else { return };
    // SAFETY: the live manager; the byte is the row's field.
    let queued = unsafe { manager.add(layout.apply_flag) };
    // SAFETY: as above.
    if unsafe { queued.read_volatile() } != 1 {
        return;
    }
    let apply = APPLY_AT.load(Ordering::Acquire);
    if apply == 0 {
        stop(SEAM, NOT_INSTALLED);
    }
    // SAFETY: the site table names this place, and its bytes were checked at
    // install.
    let apply: extern "system" fn(*mut u8) -> u64 = unsafe { std::mem::transmute(apply) };
    apply(manager);
    // SAFETY: as the read above.
    unsafe { queued.write_volatile(0) };
}

/// [`follow`], then the engine's update unchanged. One argument (its result in `al` is ignored
/// by both callers).
pub extern "system" fn settings_update(manager: *mut u8) -> u64 {
    MANAGER.store(manager, Ordering::Relaxed);
    follow(manager);
    let original = ORIGINAL_UPDATE.load(Ordering::Acquire);
    if original == 0 {
        stop(SEAM, NOT_INSTALLED);
    }
    // SAFETY: the detour stored the displaced entry plus the rest of the
    // function: the engine's own update, same signature.
    let engine: extern "system" fn(*mut u8) -> u64 = unsafe { std::mem::transmute(original) };
    engine(manager)
}

/// The members' raw values in the wrapper `current` (the plan proved every
/// member inside it, decode); 0 for a setting this version has no member for.
pub(crate) fn levels_of(current: &[u8], layout: &Layout) -> [u32; KNOB_COUNT] {
    let mut levels = [0u32; KNOB_COUNT];
    for (level, knob) in levels.iter_mut().zip(KNOBS) {
        let Some(span) = knob.span() else { continue };
        *level = match current[layout.collection + span.start..layout.collection + span.end] {
            [byte] => u32::from(byte),
            [a, b, c, d] => u32::from_le_bytes([a, b, c, d]),
            _ => 0,
        };
    }
    levels
}

fn serve(manager: *mut u8) {
    count!(super::UPDATES_SERVED);
    let (Some(layout), false) = (LAYOUT.get(), manager.is_null()) else { return };
    // SAFETY: the live manager the title passed; its current wrapper is
    // `layout.wrapper_len` bytes at `layout.current` (row fields).
    let current = unsafe { std::slice::from_raw_parts(manager.add(layout.current), layout.wrapper_len) };
    if hub::wants_title_levels() {
        hub::publish_title_levels(levels_of(current, layout));
    }
    if !hub::title_request_waiting() {
        return;
    }
    let graph = BOOT_GRAPH_AT.load(Ordering::Relaxed);
    // SAFETY: the manager's two request bytes and the title's own global (row
    // `boot_graph_clear`, stored before the detour): an aligned 8-byte read.
    let (apply, deferred, graph_now) = unsafe {
        (
            manager.add(layout.apply_flag).read_volatile(),
            manager.add(layout.deferred_flag).read_volatile(),
            (graph as *const usize).read_volatile(),
        )
    };
    if let Err(held) = gate(apply, deferred, BOOT_GRAPH_ENDED.load(Ordering::Acquire), graph_now, reset_unwaited()) {
        // The title is still booting, or applies a request of its own or an
        // earlier one of ours: the request waits for a later update, and
        // the menu says for what.
        count!(super::REQUESTS_HELD);
        hub::title_request_held(held.text());
        return;
    }
    // The title's own values, once, before the first request reaches it:
    // what a member given back to the title is asked at.
    if hub::wants_title_own() {
        hub::note_title_own(levels_of(current, layout));
    }
    let Some(request) = hub::take_title_request() else { return };
    count!(super::REQUESTS);
    let Some(mut copy) = request_copy(current, layout.collection, &request.stores) else {
        hub::title_request_answer(Err("title-settings-store-outside"));
        return;
    };
    let at = REQUEST_AT.load(Ordering::Acquire);
    if at == 0 {
        stop(SEAM, NOT_INSTALLED);
    }
    // SAFETY: the title's request (row `settings_request`), on the title's update
    // thread as its own menu calls it. The copy is the current wrapper byte for
    // byte with only the levels changed; the request copies it member by member
    // (its one string through the title's own assign) and never keeps the
    // pointer. The copy is dropped as plain bytes: nothing it shares with the
    // current wrapper is released.
    let request_fn: extern "system" fn(*mut u8, *const u8) -> u8 = unsafe { std::mem::transmute(at) };
    let changed = request_fn(manager, copy.as_mut_ptr().cast::<u8>()) != 0;
    if changed {
        count!(super::REQUESTS_CHANGED);
    }
    let reset = request.stores.iter().any(|store| store.deferred);
    tracing::info!(members = request.stores.len(), changed, reset, "settings: the title was asked");
    hub::title_request_answer(Ok(changed));
}

#[cfg(test)]
mod tests {
    use super::*;

    static CALLS: std::sync::Mutex<Vec<(&'static str, usize)>> = std::sync::Mutex::new(Vec::new());

    extern "system" fn apply(manager: *mut u8) -> u64 {
        CALLS.lock().unwrap().push(("apply", manager as usize));
        7
    }

    extern "system" fn meeting(alone: u8) {
        CALLS.lock().unwrap().push(("meeting", usize::from(alone)));
    }

    /// A played frame applies what is queued, once and before the meeting, and
    /// leaves a parked request to the frame reset.
    #[test]
    fn a_played_frame_applies_a_queued_request_before_the_meeting() {
        let layout = *LAYOUT.get_or_init(|| Layout {
            current: 0x848,
            collection: 0x450,
            wrapper_len: 0x6f8,
            apply_flag: 0x2488,
            deferred_flag: 0x248b,
        });
        APPLY_AT.store(apply as *const () as usize, Ordering::Release);
        MEETING_AT.store(meeting as *const () as usize, Ordering::Release);
        let taken = || std::mem::take(&mut *CALLS.lock().unwrap());
        apply_and_meet(std::ptr::null_mut(), 1);
        assert_eq!(taken(), [("meeting", 1)], "no update of the title came yet");
        let mut manager = vec![0u8; 0x2500];
        let at = manager.as_mut_ptr();
        apply_and_meet(at, 1);
        assert_eq!(taken(), [("meeting", 1)], "nothing queued");
        manager[layout.apply_flag] = 1;
        manager[layout.deferred_flag] = 1;
        apply_and_meet(at, 0);
        assert_eq!(taken(), [("apply", at as usize), ("meeting", 0)]);
        assert_eq!((manager[layout.apply_flag], manager[layout.deferred_flag]), (0, 1));
        apply_and_meet(at, 1);
        assert_eq!(taken(), [("meeting", 1)], "once");
    }
}
