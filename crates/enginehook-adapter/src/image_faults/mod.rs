//! Measuring build only: how often three things in the title's own code make a
//! fault of the picture.
//!
//! - **One map for two** ([`lamps`]): two lamps of a frame get the same shadow map.
//! - **Shadow gone for a moment** ([`lamps`]): a lamp loses its shadow map for one to
//!   three frames and has it again.
//! - **Hidden for a moment** ([`hidden`]): the CPU's depth picture calls a lamp's box covered
//!   for one to three frames; the same for all lamps outside a room.
//!
//! The hooks pass the title's arguments and results on and write nothing it reads.

mod hidden;
mod install;
mod lamps;
#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, PoisonError};

use enginehook_contract::refusal::{Refusal, stop};
use enginehook_telemetry::count;

use lamps::{Frame, Shadows};

pub use install::{audit, install, install_table};

/// Seam of the counts.
pub const SEAM: &str = "measure/image-faults";

const NOT_INSTALLED: Refusal = Refusal::new("image-faults-hook-without-install");

enginehook_telemetry::counters! {
    // One event a frame, with its lamps that have a shadow map.
    pub(crate) LAMPS = "image-faults/shadow-lamps";
    // Frames with as many as the title allows.
    pub(crate) FULL = "image-faults/shadow-lamps-full";
    // Two lamps that both draw have one map: one texture, as their type is the same.
    pub(crate) SHARED_MAP = "image-faults/shadow-shared-map";
    // The same place with two types: two textures, and no harm.
    pub(crate) SHARED_PLACE = "image-faults/shadow-shared-place";
    // What the title then drew into such a map: two for a clash.
    pub(crate) SHARED_DRAWS = "image-faults/shadow-shared-draws";
    // A small lamp with a middle map; of these the ones that copy a cached map into it.
    pub(crate) SMALL_IN_MIDDLE = "image-faults/shadow-small-in-middle";
    pub(crate) SMALL_CACHED = "image-faults/shadow-small-in-middle-cached";
    // The shadow gone for one to three frames, with those frames: the lamp still asked for
    // one, it did not ask, and (in both) as many lamps as allowed had one.
    pub(crate) GAP_ASKED = "image-faults/shadow-gap-asked";
    pub(crate) GAP_AWAY = "image-faults/shadow-gap-away";
    pub(crate) GAP_FULL = "image-faults/shadow-gap-full";
    // Questions whether a box is covered, and boxes covered for one to three frames: with a
    // camera that stands, and one that turns in its place.
    pub(crate) BOXES = "image-faults/box-asked";
    pub(crate) BOX_STILL = "image-faults/box-gap-still";
    pub(crate) BOX_TURNING = "image-faults/box-gap-turning";
    // All lamps outside a room gone for one to three frames.
    pub(crate) ROOM = "image-faults/room-gap";
}

/// Title addresses.
#[derive(Clone, Copy, Debug)]
struct At {
    lamps_done: usize,
    lamp_asks: usize,
    room_done: usize,
    box_covered: usize,
    /// The records of the lamps with a map, their number (`i32`) and the most there
    /// may be (`u8`).
    records: usize,
    count: usize,
    limit: usize,
    /// The camera's matrix, 4 by 4 floats, and its place, three.
    matrix: usize,
    place: usize,
    /// Whether the lamps outside are seen from the room (`u8`).
    outside: usize,
}

static AT: OnceLock<At> = OnceLock::new();

fn at() -> &'static At {
    AT.get().unwrap_or_else(|| stop(SEAM, NOT_INSTALLED))
}

/// The frame, one more each time its lamps have their maps. It begins past the
/// frames that a fresh stamp of 0 would be taken for.
static FRAME: AtomicU32 = AtomicU32::new(16);
/// One more with each frame whose camera is not that of the frame before.
static VIEW: AtomicU32 = AtomicU32::new(0);
/// The frame in which two lamps last had the map of this place and type.
static SHARED: [[AtomicU32; lamps::KINDS]; lamps::PLACES] = [const { [const { AtomicU32::new(0) }; lamps::KINDS] }; lamps::PLACES];

/// What a frame is held against.
struct Before {
    shadows: Shadows,
    camera: ([u32; 16], [u32; 3]),
}

static BEFORE: Mutex<Option<Before>> = Mutex::new(None);

thread_local! {
    /// The lamps that asked for a map in this frame. The title asks and gives on one thread.
    static ASKED: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

/// The cases of a kind that are written to the log one by one.
const TOLD: u32 = 40;

/// Whether this case of `told`'s kind is one of the first.
fn first(told: &AtomicU32) -> bool {
    told.load(Relaxed) < TOLD && told.fetch_add(1, Relaxed) < TOLD
}

/// One value of the title's memory.
///
/// # Safety
/// `at` is mapped, readable and aligned for `T`, which any bytes make.
unsafe fn read<T: Copy>(at: usize) -> T {
    // SAFETY: by this function's contract.
    unsafe { (at as *const T).read_volatile() }
}

/// The hook where the frame's lamps have their maps: runs the title's last step
/// (copies of lamps), then looks.
extern "system" fn lamps_done(list: usize, copies: u64) -> u64 {
    let at = at();
    // SAFETY: the verified call's own target, which reads `rcx` and `dl`.
    let run: extern "system" fn(usize, u64) -> u64 = unsafe { std::mem::transmute(at.lamps_done) };
    let result = run(list, copies);
    // SAFETY: globals of the verified image, on the thread that writes them.
    let (frame, camera) = unsafe { (lamps::frame(at), (read(at.matrix), read(at.place))) };
    ASKED.with_borrow_mut(|asked| {
        look(&frame, camera, asked);
        asked.clear();
    });
    result
}

/// Counts what the frame shows.
fn look(frame: &Frame, camera: ([u32; 16], [u32; 3]), asked: &[u64]) {
    static MAPS: AtomicU32 = AtomicU32::new(0);
    static GAPS: AtomicU32 = AtomicU32::new(0);
    let now = FRAME.fetch_add(1, Relaxed) + 1;
    count!(LAMPS, frame.lamps.len());
    if frame.full {
        count!(FULL);
    }
    for lamp in frame.lamps.iter().filter(|lamp| lamp.small_in_middle()) {
        count!(SMALL_IN_MIDDLE);
        if lamp.cached {
            count!(SMALL_CACHED);
        }
    }
    for (a, b) in lamps::shared(&frame.lamps) {
        if a.kind != b.kind {
            count!(SHARED_PLACE);
            continue;
        }
        count!(SHARED_MAP);
        if let Some(stamp) = SHARED.get(a.place as usize).and_then(|kinds| kinds.get(a.kind as usize)) {
            stamp.store(now, Relaxed);
        }
        if first(&MAPS) {
            tracing::info!(frame = now, place = a.place, kind = a.kind, tiers = ?[a.tier, b.tier], cached = ?[a.cached, b.cached], lamps = frame.lamps.len(), "image-faults: two lamps have one shadow map");
        }
    }
    let mut before = BEFORE.lock().unwrap_or_else(PoisonError::into_inner);
    let before = before.get_or_insert_with(|| Before { shadows: Shadows::default(), camera });
    if before.camera != camera {
        before.camera = camera;
        VIEW.fetch_add(1, Relaxed);
    }
    before.shadows.frame(frame, asked, |gap| {
        if gap.asked {
            count!(GAP_ASKED, gap.frames);
        } else {
            count!(GAP_AWAY, gap.frames);
        }
        if gap.full {
            count!(GAP_FULL, gap.frames);
        }
        if first(&GAPS) {
            tracing::info!(frame = now, lamp = format_args!("{:#x}", gap.lamp), frames = gap.frames, asked = gap.asked, full = gap.full, "image-faults: a lamp was without its shadow for a moment");
        }
    });
}

/// The eight arguments of the title's look at a lamp that asks for a map.
type Asks = extern "system" fn(u64, u64, u64, u64, u64, u64, u64, u64) -> u64;

/// The hook at the first pass over the lamps that ask; `lamp` is the lamp's number.
#[allow(clippy::too_many_arguments)]
extern "system" fn lamp_asks(a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, lamp: u64) -> u64 {
    // SAFETY: the verified call's own target: four registers and four stack slots.
    let run = unsafe { std::mem::transmute::<usize, Asks>(at().lamp_asks) };
    ASKED.with_borrow_mut(|asked| asked.push(lamp));
    run(a1, a2, a3, a4, a5, a6, a7, lamp)
}

/// The hook where the title knows whether the lamps outside are seen.
extern "system" fn room_done() {
    static SEEN: Mutex<Option<hidden::Seen>> = Mutex::new(None);
    let at = at();
    // SAFETY: the verified call's own target, without argument or result.
    let run: extern "system" fn() = unsafe { std::mem::transmute(at.room_done) };
    run();
    // SAFETY: the byte this function just wrote.
    let covered = unsafe { read::<u8>(at.outside) } == 0;
    let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    let (now, gap) = hidden::step(*seen, FRAME.load(Relaxed), covered, 0);
    *seen = Some(now);
    if let Some(gap) = gap {
        count!(ROOM, gap.frames);
        tracing::info!(frames = gap.frames, "image-faults: the lamps outside were gone for a moment");
    }
}

/// The hook at question `N` whether a box is covered: two corners and the eye.
extern "system" fn box_covered<const N: usize>(low: usize, high: usize, eye: usize) -> bool {
    static GAPS: AtomicU32 = AtomicU32::new(0);
    // SAFETY: the verified calls' own target.
    let run: extern "system" fn(usize, usize, usize) -> bool = unsafe { std::mem::transmute(at().box_covered) };
    let covered = run(low, high, eye);
    count!(BOXES);
    // SAFETY: the title's three vectors of four floats, which it just read.
    let key = hidden::key(N as u64, unsafe { [read(low), read(high), read(eye)] });
    if let Some(gap) = hidden::asked(key, FRAME.load(Relaxed), covered, VIEW.load(Relaxed)) {
        if gap.still {
            count!(BOX_STILL, gap.frames);
        } else {
            count!(BOX_TURNING, gap.frames);
        }
        if first(&GAPS) {
            tracing::info!(question = N, frames = gap.frames, still = gap.still, "image-faults: a lamp's box was covered for a moment");
        }
    }
    covered
}

/// A draw of the frame's shadow map of `place` (the title's number, 84 more than the
/// map's) for a lamp of `kind`, by the hook of [`crate::shadow_lights`].
pub(crate) fn drawn(place: u32, kind: u32) {
    let map = place.checked_sub(lamps::FIRST_PLACE).and_then(|place| SHARED.get(place as usize));
    if let Some(stamp) = map.and_then(|kinds| kinds.get(kind as usize))
        && FRAME.load(Relaxed).wrapping_sub(stamp.load(Relaxed)) <= 1
    {
        count!(SHARED_DRAWS);
    }
}
