//! Reflections reset: buffers two lists share are freed once, and each list
//! keeps its own.
//!
//! The reflections keep three tile buffers and their views in one pair of
//! arrays and three more in a second pair. Where the reflections run at the
//! screen's resolution (the Ultra level) the title's set-up puts the second
//! pair's pointers in the first as well, and its teardown, at each frame
//! reset and at the end, deletes what both hold: every object twice. Found
//! by sov87 (Ultra RT 2.0) and ported by Legend (1d9684a) and
//! larp-more-better, GPL-3.0. The teardown skips a null entry, so the first
//! pair's copies are cleared before it runs.
//!
//! The set-up makes each object anew from what its slot holds. After the
//! screen's resolution that is the second pair's in both, so at the next lower
//! level both lists went into one buffer and reflections broke into squares
//! until the next start. Before the set-up runs the first pair gets back what
//! it had of its own ([`with_own`]), and so does the teardown, which frees it.
//! (Origin: NOTICE.)

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use enginehook_contract::refusal::stop;

use super::{NOT_INSTALLED, SEAM, own};

/// Pointers in each array.
pub(super) const ENTRIES: usize = 3;
pub(super) type Pointers = [AtomicU64; ENTRIES];

/// The addresses of the arrays: `[first, second]` for buffers and for views.
#[derive(Clone, Copy, Debug)]
pub(super) struct At {
    pub buffers: [usize; 2],
    pub views: [usize; 2],
}

pub(super) static AT: OnceLock<At> = OnceLock::new();
/// The teardown's displaced entry, set by its detour.
pub(super) static DESTROY: AtomicUsize = AtomicUsize::new(0);

/// The title's set-up, `void(pointer)`: its displaced entry, set by its detour.
pub(super) static SETUP: AtomicUsize = AtomicUsize::new(0);
/// What the first pair has of its own while its slots hold the second one's:
/// buffers and views.
static OWN: [Pointers; 2] = [const { [const { AtomicU64::new(0) }; ENTRIES] }; 2];

fn shares(first: &AtomicU64, second: &AtomicU64) -> bool {
    let pointer = first.load(Ordering::Acquire);
    pointer != 0 && pointer == second.load(Ordering::Acquire)
}

/// Runs `setup` with every slot of `first` that holds the object of the same slot
/// of `second` given back what `own` kept for it, or nothing. What `setup` takes
/// out of `first` for the second one's goes to `own`. How many were shared.
pub(super) fn with_own(lists: [(&Pointers, &Pointers, &Pointers); 2], setup: impl FnOnce()) -> usize {
    let each = || lists.into_iter().flat_map(|(first, second, own)| first.iter().zip(second).zip(own));
    let shared = lists.into_iter().map(|(first, second, own)| clear_shared(first, second, own)).sum();
    let before: Vec<u64> = each().map(|((first, _), _)| first.load(Ordering::Acquire)).collect();
    setup();
    for (((first, second), own), before) in each().zip(before) {
        if before != 0 && before != first.load(Ordering::Acquire) && shares(first, second) {
            own.store(before, Ordering::Release);
        }
    }
    shared
}

/// In place of the set-up.
pub(super) extern "system" fn setup(reset: usize) {
    let Some(at) = AT.get() else { stop(SEAM, NOT_INSTALLED) };
    // SAFETY: the set-up as the title wrote it: one pointer, no result.
    let titles: extern "system" fn(usize) = unsafe { std::mem::transmute::<usize, extern "system" fn(usize)>(own(&SETUP)) };
    // SAFETY: arrays of three aligned pointers of the verified image, which the
    // title writes only in this function and in the teardown, on this thread.
    let slots = |address: usize| unsafe { &*(address as *const Pointers) };
    let [buffers, views] = [at.buffers, at.views].map(|pair| pair.map(slots));
    let shared = with_own([(buffers[0], buffers[1], &OWN[0]), (views[0], views[1], &OWN[1])], || titles(reset));
    if shared != 0 {
        tracing::info!(shared, "title-fixes: the reflections' first list of tiles has its own buffers again");
    }
}

/// Gives every entry of `first` that `second` holds too what `own` kept for it, or
/// nothing; how many.
pub(super) fn clear_shared(first: &Pointers, second: &Pointers, own: &Pointers) -> usize {
    let mut cleared = 0;
    for ((first, second), own) in first.iter().zip(second).zip(own) {
        if shares(first, second) {
            first.store(own.swap(0, Ordering::AcqRel), Ordering::Release);
            cleared += 1;
        }
    }
    cleared
}

/// In place of the teardown `void()`.
pub(super) extern "system" fn destroy() {
    let Some(at) = AT.get() else { stop(SEAM, NOT_INSTALLED) };
    let mut cleared = 0;
    for ([first, second], own) in [at.buffers, at.views].into_iter().zip(&OWN) {
        // SAFETY: two arrays of three aligned pointers of the verified image;
        // the title is about to free and clear them on this thread.
        cleared += unsafe { clear_shared(&*(first as *const Pointers), &*(second as *const Pointers), own) };
    }
    if cleared != 0 {
        tracing::info!(cleared, "title-fixes: shared reflection buffers are freed once");
    }
    // SAFETY: the teardown as the title wrote it, no argument and no result.
    let destroy: extern "system" fn() = unsafe { std::mem::transmute::<usize, extern "system" fn()>(own(&DESTROY)) };
    destroy();
}
