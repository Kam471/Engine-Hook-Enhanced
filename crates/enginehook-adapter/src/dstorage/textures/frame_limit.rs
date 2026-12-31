//! The per-frame limit on the preparation of streamed textures (seam
//! `content/texture-stream`).
//!
//! The title prepares the groups of changed textures (its jobs) one after the
//! other on the render thread, before it opens the frame. Each job holds the
//! frame from which it may run, and the title's own loop stops at the first
//! one that is not due. When a frame has spent [`MOST`] on groups, the next
//! one is made due in the next frame: the loop stops there by itself, and the
//! order of the groups stays. The check comes after a group, so one always
//! runs. A drain that must take everything at once (a flush, a reset, a
//! request that waited too long) does not look at the field.
//!
//! Everything here runs under the title's own lock on its job lists.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use enginehook_d3d12::present::pacer;
use enginehook_telemetry::count;

use super::block::job;
use super::engine::Facts;

/// The time a frame may spend on groups before the next one is put off.
/// Simulated on our flights: with 3 ms almost no frame is cut, below 0.5 ms
/// the groups come faster than they go (up to 101 waiting), with 1 ms the
/// slowest frames lose 0.1 to 0.3 ms and a group is late by about one frame.
const MOST: Duration = Duration::from_millis(1);

/// With this many groups waiting none is put off. The title has 64 jobs, and
/// with none free it changes no texture at all in that frame; a full queue
/// also makes a texture late by as many frames as it is long.
const WAITING_MOST: u32 = 8;

/// The groups' time in the frame that is being prepared.
struct Spent {
    frame: AtomicU32,
    ns: AtomicU64,
    /// The last frame whose next group was put off.
    cut: AtomicU32,
}

static SPENT: Spent = Spent::new();

impl Spent {
    const fn new() -> Self {
        Self { frame: AtomicU32::new(u32::MAX), ns: AtomicU64::new(0), cut: AtomicU32::new(u32::MAX) }
    }

    /// Adds a group that ran in `frame`; the frame's whole time so far.
    fn add(&self, frame: u32, time: Duration) -> Duration {
        let before = if self.frame.load(Relaxed) == frame { self.ns.load(Relaxed) } else { 0 };
        let ns = before.saturating_add(u64::try_from(time.as_nanos()).unwrap_or(u64::MAX));
        self.frame.store(frame, Relaxed);
        self.ns.store(ns, Relaxed);
        Duration::from_nanos(ns)
    }
}

/// What became of the group after the one that just ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    /// There is none.
    Nothing,
    /// The title itself holds it for a later frame.
    Held,
    /// Put off to the next frame, with this many groups waiting.
    PutOff(u32),
    /// Too many are waiting: it may run now.
    Full,
}

/// A group ran from `began` until now and is off the pending list.
///
/// # Safety
/// The facts are the verified site rows' and the caller holds the title's lock
/// on its job lists, as the drain does.
pub(super) unsafe fn ran(f: &Facts, began: Instant) {
    // SAFETY: the title's frame number, a u32 its render thread writes.
    let frame = unsafe { AtomicU32::from_ptr(f.frame as *mut u32) }.load(Relaxed);
    if SPENT.cut.load(Relaxed) == frame {
        count!(super::STREAM_RUN_AT_ONCE);
    }
    if SPENT.add(frame, began.elapsed()) < MOST || !pacer::in_play() || !enginehook_telemetry::ab_on!("texture-limit", true) {
        return;
    }
    // SAFETY: the pending list's head, under the title's lock.
    let head = unsafe { (f.pending_head as *const *mut u8).read() };
    // SAFETY: a list of the title's jobs, under its lock.
    match unsafe { put_off(head, f.gate, frame) } {
        Next::PutOff(_waiting) => {
            SPENT.cut.store(frame, Relaxed);
            count!(super::STREAM_PUT_OFF, _waiting);
        }
        Next::Full => count!(super::STREAM_NOT_PUT_OFF),
        Next::Nothing | Next::Held => {}
    }
}

/// Makes the job at `head` due in the frame after `frame`, unless the title
/// holds it already or [`WAITING_MOST`] jobs wait.
///
/// # Safety
/// `head` is null or the first job of a null-ended list that nobody else
/// changes meanwhile; `gate` is the offset of a job's due frame.
unsafe fn put_off(head: *mut u8, gate: usize, frame: u32) -> Next {
    if head.is_null() {
        return Next::Nothing;
    }
    // SAFETY: by this function's contract, a u32 field of a live job.
    let due = unsafe { head.add(gate) }.cast::<u32>();
    // SAFETY: as above.
    if unsafe { due.read() } > frame {
        return Next::Held;
    }
    let (mut waiting, mut at) = (0, head);
    while !at.is_null() {
        waiting += 1;
        if waiting == WAITING_MOST {
            return Next::Full;
        }
        // SAFETY: a live job of the list; its first field is the next one.
        at = unsafe { at.add(job::NEXT).cast::<*mut u8>().read() };
    }
    // SAFETY: as above. The title writes the field again when the job is retired.
    unsafe { due.write(frame.wrapping_add(1)) };
    Next::PutOff(waiting)
}

#[cfg(test)]
#[path = "tests/frame_limit.rs"]
mod tests;
