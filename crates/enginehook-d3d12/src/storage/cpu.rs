//! Our threads that unpack the units stored in blocks.
//!
//! A load of [`StoredCodec::Blocks`](enginehook_contract::plan::StoredCodec)
//! goes to the same queue and batch as every other, in an application format.
//! DirectStorage reads it into its own memory, hands it out here, and once
//! answered copies the bytes to the destination and counts the batch as always.
//!
//! **An answer on every path.** A batch ends only when each of its units is
//! answered, the staging memory of every load is held until then, and
//! `IDStorageQueue::Close` waits for it. So a thread here takes no lock of the
//! title, waits for nothing but its next unit, and answers a unit it could not
//! unpack with a failure: the batch is then read once more (`again.rs`), and a
//! second failure is the STRICT STOP `storage-request-failed`. The threads
//! start before the first queue and end after the last one closed.
//!
//! **A large unit is everybody's.** Its blocks stand alone
//! (`enginehook_cache::blocks::Blocks`): every thread that is free unpacks one at a
//! time, and whoever ends the last one answers the unit. No thread waits for
//! another. Each takes in turn a block of the oldest large unit and a new unit,
//! so neither kind holds back the other.
//!
//! **Damaged bytes** never reach the decoder: the unit's header and each block
//! carry a checksum, looked at by the thread that uses them.

use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use enginehook_cache::CACHE_ENTRY_CORRUPT;
use enginehook_cache::blocks::{Blocks, CODEC_UNKNOWN, ORDER_UNKNOWN};
use enginehook_contract::refusal::{Refusal, hresult, stop_with};
use enginehook_telemetry::timed;
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Threading::{
    CreateEventW, GetCurrentThread, INFINITE, ResetEvent, SetEvent, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL, WaitForMultipleObjects,
};
use windows::core::{HRESULT, Interface};

use super::ffi::{self, CustomRequest, CustomResult, IDStorageCustomDecompressionQueue1, IDStorageFactory1};

/// The threads or their events could not be made.
pub const CPU_START: Refusal = Refusal::new("storage-cpu-start");
/// DirectStorage refused to hand out a unit or to take its answer.
pub const CPU_QUEUE: Refusal = Refusal::new("storage-cpu-queue");
/// A load for these threads on a storage opened without them.
pub const CPU_NONE: Refusal = Refusal::new("storage-cpu-not-started");

/// The bytes are not those that were stored (`ERROR_CRC`).
pub(super) const DAMAGED: HRESULT = HRESULT(0x8007_0017_u32 as i32);
/// The unit unpacks to another length than the load asked for
/// (`ERROR_BAD_LENGTH`).
pub(super) const LENGTH: HRESULT = HRESULT(0x8007_0018_u32 as i32);
/// The unit is of a form this program does not know (`ERROR_NOT_SUPPORTED`).
pub(super) const UNKNOWN: HRESULT = HRESULT(0x8007_0032_u32 as i32);
/// The decoder refused them (`E_FAIL`).
pub(super) const NOT_UNPACKED: HRESULT = HRESULT(0x8000_4005_u32 as i32);

/// Threads on a PC with `logical` processors (pure). Two at the least, so
/// that one long unit does not hold back the others; four at the most: every
/// unit of the city flight is the work of a few hundredths of one processor,
/// and only a burst has use for more than two.
pub(super) fn threads(logical: usize) -> usize {
    (logical / 4).clamp(2, 4)
}

/// [`threads`] of this PC, for [`Options::cpu_threads`](super::Options).
pub(super) fn threads_here() -> usize {
    threads(std::thread::available_parallelism().map_or(1, std::num::NonZero::get))
}

/// The answer to a unit its reader refuses, whose name goes to the log.
fn answer_of(why: Refusal) -> HRESULT {
    tracing::error!(why = why.name(), "DirectStorage: a unit for our threads is refused");
    match why {
        CACHE_ENTRY_CORRUPT => DAMAGED,
        CODEC_UNKNOWN | ORDER_UNKNOWN => UNKNOWN,
        _ => NOT_UNPACKED,
    }
}

/// Unpacks the block `at` of `blocks` to its place in the unit at `dst`,
/// through `room` (kept between units, grown to the largest block): normal
/// memory, because the runtime's is write-combined and the decoder reads back
/// what it wrote. From there the bytes go to their place once, in order.
///
/// # Safety
/// `dst` holds [`Blocks::raw_len`] bytes, and nobody else has this block's.
unsafe fn land(blocks: &Blocks<'_>, at: usize, dst: *mut u8, room: &mut Vec<u8>) -> Result<(), HRESULT> {
    if room.len() < blocks.room() {
        room.resize(blocks.room(), 0);
    }
    let range = blocks.raw(at);
    // SAFETY: the block lies within the unit, and is this caller's alone (its
    // promise); the runtime's memory overlaps neither `room` nor the stored bytes.
    let out = unsafe { std::slice::from_raw_parts_mut(dst.add(range.start), range.len()) };
    blocks.unpack(at, room, out).map_err(answer_of)
}

/// A unit of more than one block, taken apart by the threads.
struct Large {
    id: u64,
    /// The runtime's memory: read and written by steps alone, each before it
    /// is counted out of `left`, and so before the answer.
    blocks: Blocks<'static>,
    dst: *mut u8,
    /// The first block nobody took.
    next: AtomicUsize,
    /// Blocks not ended.
    left: AtomicUsize,
    /// The first failure; 0 for none.
    failed: AtomicI32,
}

// SAFETY: `dst` is the runtime's memory of this unit; each step writes a range
// of its own.
unsafe impl Send for Large {}
// SAFETY: as above.
unsafe impl Sync for Large {}

impl Large {
    /// # Safety
    /// `dst` holds [`Blocks::raw_len`] bytes of this unit's until its answer.
    unsafe fn new(id: u64, blocks: Blocks<'static>, dst: *mut u8) -> Self {
        let left = AtomicUsize::new(blocks.count());
        Self { id, blocks, dst, next: AtomicUsize::new(0), left, failed: AtomicI32::new(0) }
    }

    /// The next block, for the caller alone; none is left after the last.
    fn claim(&self) -> Option<usize> {
        let at = self.next.fetch_add(1, Ordering::Relaxed);
        (at < self.blocks.count()).then_some(at)
    }

    /// Unpacks the block `at` in place; the unit's answer when it was the last
    /// to end.
    fn step(&self, at: usize, room: &mut Vec<u8>) -> Option<HRESULT> {
        // A unit that failed is only counted out.
        if self.failed.load(Ordering::Relaxed) == 0 {
            // SAFETY: the promise of `new`; `claim` gave this block to one.
            let done = guarded(|| unsafe { land(&self.blocks, at, self.dst, room) });
            if let Err(why) = done {
                let _ = self.failed.compare_exchange(0, why.0, Ordering::Relaxed, Ordering::Relaxed);
            }
        }
        // The last one sees every other's bytes and failure.
        (self.left.fetch_sub(1, Ordering::AcqRel) == 1).then(|| HRESULT(self.failed.load(Ordering::Relaxed)))
    }
}

/// `work`, whose panic is a failure like any other: the unit still has its
/// answer.
fn guarded(work: impl FnOnce() -> Result<(), HRESULT>) -> Result<(), HRESULT> {
    catch_unwind(AssertUnwindSafe(work)).unwrap_or(Err(NOT_UNPACKED))
}

/// An event of ours.
struct Event(HANDLE);

// SAFETY: an event handle may be used from any thread; closed once, in `Drop`.
unsafe impl Send for Event {}
// SAFETY: as above.
unsafe impl Sync for Event {}

impl Drop for Event {
    fn drop(&mut self) {
        // SAFETY: a handle of ours, closed once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

struct Shared {
    /// Taking a unit is one thread's at a time: the header does not say that
    /// the call may run on several at once.
    queue: Mutex<IDStorageCustomDecompressionQueue1>,
    /// The large units with a block to take, oldest first.
    large: Mutex<VecDeque<Arc<Large>>>,
    /// Set as long as `large` holds one; changed under its lock.
    more: Event,
    stop: Event,
}

impl Shared {
    fn lock_large(&self) -> std::sync::MutexGuard<'_, VecDeque<Arc<Large>>> {
        self.large.lock().unwrap_or_else(|p| p.into_inner())
    }

    fn add_large(&self, unit: Large) {
        let mut large = self.lock_large();
        large.push_back(Arc::new(unit));
        // SAFETY: a live event of ours.
        let _ = unsafe { SetEvent(self.more.0) };
    }

    /// A block of the oldest large unit, for the caller alone.
    fn claim(&self) -> Option<(Arc<Large>, usize)> {
        let mut large = self.lock_large();
        let unit = Arc::clone(large.front()?);
        let block = unit.claim();
        if block.is_none_or(|at| at + 1 == unit.blocks.count()) {
            large.pop_front();
            if large.is_empty() {
                // SAFETY: a live event of ours.
                let _ = unsafe { ResetEvent(self.more.0) };
            }
        }
        block.map(|at| (unit, at))
    }
}

// SAFETY: DirectStorage's objects are not bound to a thread; the interface is
// used to take units under the mutex, and to answer them, which `dstorage.h`
// allows from any thread and in any order.
unsafe impl Send for Shared {}
// SAFETY: as above.
unsafe impl Sync for Shared {}

/// The threads. Dropped after every queue closed.
pub(super) struct Unpackers {
    shared: Arc<Shared>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

impl Unpackers {
    /// Starts `count` threads.
    pub(super) fn start(factory: &IDStorageFactory1, count: usize) -> Result<Self, Refusal> {
        let failed = |what: &str| tracing::error!(why = CPU_START.name(), what, "DirectStorage units on the CPU");
        let queue = factory.cast::<IDStorageCustomDecompressionQueue1>().map_err(|error| {
            failed(&error.message());
            CPU_START
        })?;
        // SAFETY: plain creation; the event stays set until reset.
        let event = || unsafe { CreateEventW(None, true, false, None) }.map(Event).map_err(|_| CPU_START);
        let (more, stop) = (event()?, event()?);
        // From here a refusal drops `own`, which ends the threads already made.
        let mut own = Self { shared: Arc::new(Shared { queue: Mutex::new(queue), large: Mutex::default(), more, stop }), threads: Vec::with_capacity(count) };
        for at in 0..count {
            let shared = Arc::clone(&own.shared);
            let thread = std::thread::Builder::new().name(format!("storage-unpack-{at}")).spawn(move || run(&shared));
            own.threads.push(thread.map_err(|error| {
                failed(&error.to_string());
                CPU_START
            })?);
        }
        tracing::info!(threads = count, "DirectStorage: our threads unpack the units stored in blocks");
        Ok(own)
    }
}

impl Drop for Unpackers {
    fn drop(&mut self) {
        // SAFETY: a live event of ours.
        let _ = unsafe { SetEvent(self.shared.stop.0) };
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

/// One thread: a unit at a time until [`Unpackers`] drops.
fn run(shared: &Shared) {
    // A title thread may wait for the batch, holding a lock of its own. On a PC
    // whose processors are all taken a thread of the title's priority waits for
    // its turn far longer than it unpacks.
    let _ = crate::workers::place_current(crate::workers::Work::Waited);
    // SAFETY: the calling thread's own handle. Refused, it works at the usual one.
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL) };
    let queue = shared.queue.lock().unwrap_or_else(|p| p.into_inner()).clone();
    // SAFETY: a live queue; the answer is a handle of our own. It stays set
    // while units wait, so every thread may wait for it.
    let work = Event(HANDLE(unsafe { queue.GetEvent() }));
    let mut room = Vec::new();
    let answer = |id: u64, result: HRESULT| {
        if result.is_err() {
            tracing::error!(hresult = format_args!("{:#010x}", result.0), "DirectStorage: a unit could not be unpacked on the CPU, its batch fails");
        }
        let result = CustomResult { id, result };
        // SAFETY: one record; the unit's memory is not used after it.
        let hr = unsafe { queue.SetRequestResults(1, &result) };
        if hr.is_err() {
            refused("SetRequestResults", hr);
        }
    };
    loop {
        let step = shared.claim();
        let mut idle = step.is_none();
        if let Some((unit, at)) = step {
            timed!(super::STORAGE_CPU_TIME);
            if let Some(result) = unit.step(at, &mut room) {
                answer(unit.id, result);
            }
        }
        if let Some(unit) = take(shared) {
            idle = false;
            timed!(super::STORAGE_CPU_TIME);
            if let Some(result) = begin(shared, &unit, &mut room) {
                answer(unit.id, result);
            }
        }
        if !idle {
            continue;
        }
        // SAFETY: three live handles.
        let woken = unsafe { WaitForMultipleObjects(&[shared.stop.0, work.0, shared.more.0], false, INFINITE) };
        if woken == WAIT_OBJECT_0 {
            return;
        }
        if !(1..=2).contains(&woken.0.wrapping_sub(WAIT_OBJECT_0.0)) {
            refused("wait", windows::core::Error::from_thread().code());
        }
    }
}

/// The next unit handed out, if one waits.
fn take(shared: &Shared) -> Option<CustomRequest> {
    // SAFETY: an all-zero record is valid (integers and pointers).
    let mut unit = unsafe { std::mem::zeroed::<CustomRequest>() };
    let mut count = 0;
    let queue = shared.queue.lock().unwrap_or_else(|p| p.into_inner());
    // SAFETY: room for the one record asked for, and a count.
    let hr = unsafe { queue.GetRequests1(ffi::SELECT_CUSTOM, 1, &mut unit, &mut count) };
    if hr.is_err() {
        refused("GetRequests1", hr);
    }
    (count != 0).then_some(unit)
}

/// Checks `unit` and unpacks it into the runtime's memory, or hands a large one
/// to every thread; what to answer now, if anything. Never unwinds.
fn begin(shared: &Shared, unit: &CustomRequest, room: &mut Vec<u8>) -> Option<HRESULT> {
    let mut large = None;
    let done = guarded(|| {
        if u64::from(unit.format) != ffi::FORMAT_CPU || unit.src.is_null() || unit.dst.is_null() {
            return Err(LENGTH);
        }
        let (Ok(len), Ok(raw_len)) = (usize::try_from(unit.src_size), usize::try_from(unit.dst_size)) else { return Err(LENGTH) };
        // SAFETY: the runtime's memory of this unit, alive until its answer;
        // nothing here uses it later ([`Large::blocks`]).
        let stored: &'static [u8] = unsafe { std::slice::from_raw_parts(unit.src, len) };
        let blocks = Blocks::of(stored).map_err(answer_of)?;
        if blocks.raw_len() != raw_len {
            return Err(LENGTH);
        }
        if blocks.count() > 1 {
            // SAFETY: the runtime gave `raw_len` bytes at `dst`, this unit's
            // until its answer.
            large = Some(unsafe { Large::new(unit.id, blocks, unit.dst) });
            return Ok(());
        }
        // SAFETY: as above; the unit's only block.
        unsafe { land(&blocks, 0, unit.dst, room) }
    });
    match (done, large) {
        (Err(why), _) => Some(why),
        (Ok(()), None) => Some(HRESULT(0)),
        (Ok(()), Some(large)) => {
            shared.add_large(large);
            None
        }
    }
}

/// The STRICT STOP of a runtime that hands out or takes nothing any more: the
/// units left would never be answered.
#[cold]
fn refused(call: &'static str, hr: HRESULT) -> ! {
    use enginehook_contract::refusal::Value;
    stop_with("d3d12/storage", CPU_QUEUE, &[("call", Value::Name(call)), ("hresult", hresult(hr.0))])
}

#[cfg(test)]
#[path = "tests/cpu.rs"]
mod tests;
