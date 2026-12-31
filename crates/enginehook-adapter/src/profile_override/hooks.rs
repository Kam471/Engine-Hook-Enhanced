use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use enginehook_contract::refusal::stop;
use enginehook_settings::hub;
use enginehook_settings::knobs::Store;
use enginehook_telemetry::count;

use super::decode::{Layout, in_wrapper, values, write, write_start};
use super::{NO_LANGUAGE, NO_WRAPPER, NOT_INSTALLED, SEAM, START_OUTSIDE};

/// The engine's own apply (the displaced entry), set by the detour.
pub static ORIGINAL_APPLY: AtomicUsize = AtomicUsize::new(0);
/// The members' layout.
pub static LAYOUT: OnceLock<Layout> = OnceLock::new();
/// The members the title reads once at its init, at their wrapper offsets: the
/// settings of the install, so every apply of a run writes the same.
pub static START: OnceLock<Vec<Store>> = OnceLock::new();
/// A wrapper's size.
pub static WRAPPER_LEN: AtomicUsize = AtomicUsize::new(0);

/// Where the collection is in a wrapper.
pub static COLLECTION: AtomicUsize = AtomicUsize::new(0);
/// The title's first apply of the run was seen.
static STARTED: AtomicBool = AtomicBool::new(false);

/// The title's first apply, at its boot, before its graphics init makes the
/// targets, maps and buffers whose size follows a level: every level the player
/// chose goes in here, so they are made once, at the right size, with no frame
/// reset. The title's own values are kept first. Later applies hold what
/// the title was asked since, and are left alone.
fn first_apply(wrapper: &mut [u8]) {
    let Some(own) = crate::title_settings::levels_in(wrapper) else { stop(SEAM, START_OUTSIDE) };
    hub::note_title_own(own);
    let Some(stores) = in_wrapper(hub::asked_stores(), COLLECTION.load(Ordering::Relaxed), wrapper.len()) else {
        stop(SEAM, START_OUTSIDE)
    };
    if !write_start(wrapper, &stores) {
        stop(SEAM, START_OUTSIDE);
    }
    tracing::info!(members = stores.len(), "settings: the title starts with the levels the player chose");
}

/// Puts the settings' language, subtitles and start members into the wrapper the title is
/// about to make current, then runs the title's apply unchanged (callers ignore the result or
/// pass it on, kept as `rax`).
pub extern "system" fn settings_apply(manager: *mut u8, wrapper: *mut u8, flag: u64) -> u64 {
    count!(super::APPLIES);
    let (Some(layout), Some(start)) = (LAYOUT.get(), START.get()) else { stop(SEAM, NOT_INSTALLED) };
    if wrapper.is_null() {
        stop(SEAM, NO_WRAPPER);
    }
    let Some(values) = values(layout, hub::resolved_language(), hub::subtitles()) else { stop(SEAM, NO_LANGUAGE) };
    // SAFETY: the wrapper the title hands its own apply (its queued or deferred
    // copy in the manager, or a copy on its stack), writable and `WRAPPER_LEN`
    // bytes (row field: wrapper size 0x6F8); the plan and the install proved
    // every member inside it. The title is the only other user and it is in this
    // call.
    let bytes = unsafe { std::slice::from_raw_parts_mut(wrapper, WRAPPER_LEN.load(Ordering::Relaxed)) };
    if !STARTED.swap(true, Ordering::Relaxed) {
        first_apply(bytes);
    }
    if !write(bytes, layout, values) || !write_start(bytes, start) {
        stop(SEAM, NOT_INSTALLED);
    }
    let original = ORIGINAL_APPLY.load(Ordering::Acquire);
    if original == 0 {
        stop(SEAM, NOT_INSTALLED);
    }
    // SAFETY: the detour stored the displaced entry plus the rest of the
    // function: the engine's own apply, same signature.
    let engine: extern "system" fn(*mut u8, *mut u8, u64) -> u64 = unsafe { std::mem::transmute(original) };
    engine(manager, wrapper, flag)
}
