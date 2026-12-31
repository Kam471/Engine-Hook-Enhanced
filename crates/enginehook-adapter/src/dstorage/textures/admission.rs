//! The title's answer for one texture of its per-frame job: is there room
//! (seam `content/texture-stream`).
//!
//! The title walks four lists a frame and adds each entry to one job with an
//! engine function, which answers 0 (added), 1 (no room: nothing was written) or
//! 2 (its table is full). Any answer but 0 ends the walk of that list and of the
//! lists after it.
//!
//! After an answer 1, and only then, [`past_the_room`] may let the entry in: the
//! title's function is called once more with the job's room lifted.

use enginehook_core::title_loads::{Ask, REFUSED, past_the_room};
use enginehook_telemetry::count;

use super::block::job;
use super::engine::{Facts, facts};
use crate::device;

enginehook_telemetry::counters! {
    pub ADMITTED_LOWER = "texture-stream/past-room-lower";
    pub ADMITTED_FIRST = "texture-stream/past-room-first";
}

/// The title's answer "the job's units would pass the room".
const NO_ROOM: u32 = 1;

/// Slot field: the level the slot was last assigned.
const SLOT_LEVEL: usize = 0x0D;

type Append = unsafe extern "system" fn(*mut u8, *const u8, u32, u8) -> u32;

/// Redirect of the walk's call.
pub extern "system" fn admit(job: *mut u8, page: *const u8, target: u32, category: u8) -> u32 {
    // SAFETY: the redirected call's own arguments, and the engine function and
    // table of the verified site rows.
    unsafe { admit_with(facts(), (job, page, target, category), first_block_ready) }
}

/// An empty block for small textures is on the card.
fn first_block_ready() -> bool {
    device::owner().is_some_and(|owner| owner.book().backend().allocator().first_texture_block_ready())
}

/// # Safety
/// `job` is the title's job being filled, `page` a live page record, and the
/// facts name the title's append function and slot table.
unsafe fn admit_with(f: &Facts, (job, page, target, category): (*mut u8, *const u8, u32, u8), block_ready: impl FnOnce() -> bool) -> u32 {
    // SAFETY: by this function's contract.
    let append = unsafe { std::mem::transmute::<usize, Append>(f.job_append) };
    // SAFETY: the title's own call.
    let answer = unsafe { append(job, page, target, category) };
    if answer != NO_ROOM {
        return answer;
    }
    // SAFETY: by this function's contract.
    let ask = unsafe { ask(f, page, target) };
    // SAFETY: a field of the job.
    let first_loads = unsafe { job.add(job::FIRST_LOADS).cast::<u32>().read() };
    if !past_the_room(ask, first_loads, block_ready) {
        REFUSED.note(ask);
        return NO_ROOM;
    }
    match ask {
        Ask::Lower => count!(ADMITTED_LOWER),
        _ => count!(ADMITTED_FIRST),
    }
    // The title compares the job's units with this field and writes it nowhere
    // but where it makes the job; the entries after this one are compared with
    // the room again.
    // SAFETY: a field of the job, which this thread is filling.
    unsafe {
        let room = job.add(job::CAPACITY).cast::<i32>();
        let told = room.replace(i32::MAX);
        let answer = append(job, page, target, category);
        room.write(told);
        answer
    }
}

/// What the entry asks for, from the level its slot has now.
///
/// # Safety
/// As [`admit_with`].
unsafe fn ask(f: &Facts, page: *const u8, target: u32) -> Ask {
    // SAFETY: the page record names its slot at +6; the fact `slot_table` holds
    // the pointer of the 16-byte slots.
    let current = unsafe {
        let slot = page.add(6).cast::<u16>().read();
        let slots = (f.slot_table as *const usize).read() as *const u8;
        slots.add(16 * usize::from(slot) + SLOT_LEVEL).read()
    };
    Ask::of(current, target as u8)
}

#[cfg(test)]
#[path = "tests/admission.rs"]
mod tests;
