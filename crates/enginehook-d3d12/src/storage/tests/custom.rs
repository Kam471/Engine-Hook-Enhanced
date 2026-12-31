//! What the runtime itself does with an application format (`dstorage.h`,
//! `IDStorageCustomDecompressionQueue`), on a queue of `CreateQueue`: the facts
//! `cpu.rs` and its contract stand on. The units are answered by
//! the tests themselves, on a storage opened without threads of ours; their bytes
//! are the pack's GDeflate, which the runtime does not look at. A runtime that
//! behaves otherwise fails here first.

use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::time::Duration;

use enginehook_cache::{Codec, GDeflate, Level};
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::System::Threading::WaitForSingleObject;

use super::ffi::*;
use super::tests::{DLL_DIR, STAGING, default_buffer, pack, serial, texture_128};
use super::tests_again::{bytes, image, texture_bytes};
use super::*;

const RAW: usize = 64 << 10;
/// `ERROR_CRC` as an `HRESULT`.
const FAILED: i32 = 0x8007_0017_u32 as i32;
/// Long enough for WARP to do what it would do; what is shown to wait is
/// looked at after it.
const SETTLE: Duration = Duration::from_millis(150);

/// A bare queue of `CreateQueue` beside a `GpuStorage`, whose factory it uses.
struct Raw {
    device: ID3D12Device,
    queue: IDStorageQueue2,
    custom: IDStorageCustomDecompressionQueue1,
    status: IDStorageStatusArray,
    fence: ID3D12Fence,
    file: IDStorageFile,
    entries: Vec<(u64, u32)>,
    /// After every reference to its runtime: it unloads the modules.
    storage: GpuStorage,
    dir: tempfile::TempDir,
}

// SAFETY: free-threaded objects (`dstorage.h`, D3D12); the tests share them
// with the one thread that answers.
unsafe impl Sync for Raw {}

impl Raw {
    fn new(device: ID3D12Device, entries: usize, raw: usize) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (path, entries) = pack(dir.path(), entries, raw);
        let storage = GpuStorage::open_with(Path::new(DLL_DIR), &device, STAGING, 128, Options { cpu_threads: 0, ..Options::default() }).unwrap();
        let id = storage.open_file(&path).unwrap();
        let file = storage.lanes[0].lane.file(id).unwrap();
        let factory = &storage.common.factory;
        let name = c"test".as_ptr().cast();
        let desc = QueueDesc { source_type: SOURCE_FILE, capacity: MAX_CAPACITY, priority: PRIORITY_NORMAL, name, device: device.as_raw() };
        let mut raw: *mut c_void = std::ptr::null_mut();
        // SAFETY: a valid descriptor and out pointers; each answer is owned.
        let (queue, status, custom, fence) = unsafe {
            factory.CreateQueue(&desc, &IDStorageQueue2::IID, &mut raw).unwrap();
            let queue = IDStorageQueue2::from_raw(raw);
            factory.CreateStatusArray(16, PCSTR(name), &IDStorageStatusArray::IID, &mut raw).unwrap();
            let status = IDStorageStatusArray::from_raw(raw);
            let custom = factory.cast::<IDStorageCustomDecompressionQueue1>().unwrap();
            (queue, status, custom, device.CreateFence::<ID3D12Fence>(0, D3D12_FENCE_FLAG_NONE).unwrap())
        };
        Self { device, queue, custom, status, fence, file, entries, storage, dir }
    }

    fn enqueue(&self, entry: usize, codec: StoredCodec, raw: usize, target: Target<'_>) {
        let (offset, stored_len) = self.entries[entry];
        let load = Load { file: 0, offset, stored_len, raw_len: raw as u32, codec, dst: Dst::Buffer { offset: 0 } };
        let request = super::lane::request(&load, &self.file, target);
        // SAFETY: a live queue; the file and the target outlive the request.
        unsafe { self.queue.EnqueueRequest(&request) };
    }

    fn close(&self, value: u64) {
        // SAFETY: live objects.
        unsafe {
            self.queue.EnqueueStatus(self.status.as_raw(), value as u32);
            self.queue.EnqueueSignal(self.fence.as_raw(), value);
            self.queue.Submit();
        }
    }

    /// Closes the queue; once.
    fn end(&self) {
        // SAFETY: a live queue, not used after.
        unsafe { self.queue.Close() };
    }

    /// Whether the event of waiting units is set within `ms`.
    fn set(&self, ms: u32) -> bool {
        // SAFETY: a live queue; each call answers a new handle, closed here.
        unsafe {
            let event = HANDLE(self.custom.GetEvent());
            let set = WaitForSingleObject(event, ms) == WAIT_OBJECT_0;
            CloseHandle(event).unwrap();
            set
        }
    }

    fn take(&self, max: usize) -> Vec<CustomRequest> {
        // SAFETY: an all-zero record is valid (integers and pointers).
        let mut out = vec![unsafe { std::mem::zeroed::<CustomRequest>() }; max];
        let mut count = 0;
        // SAFETY: room for `max` records.
        unsafe { self.custom.GetRequests1(SELECT_CUSTOM, max as u32, out.as_mut_ptr(), &mut count) }.unwrap();
        out.truncate(count as usize);
        out
    }

    fn answer(&self, unit: &CustomRequest, result: i32) {
        let result = CustomResult { id: unit.id, result: windows::core::HRESULT(result) };
        // SAFETY: one record.
        unsafe { self.custom.SetRequestResults(1, &result) }.unwrap();
    }

    fn unpack(&self, codec: &GDeflate, unit: &CustomRequest) {
        // SAFETY: the runtime's memory of a unit not answered yet.
        let (stored, out) = unsafe {
            (std::slice::from_raw_parts(unit.src, unit.src_size as usize), std::slice::from_raw_parts_mut(unit.dst, unit.dst_size as usize))
        };
        let mut raw = Vec::new();
        codec.decompress_cpu(stored, out.len(), &mut raw).unwrap();
        out.copy_from_slice(&raw);
        self.answer(unit, 0);
    }

    fn hresult(&self, value: u64) -> i32 {
        // SAFETY: an entry of the array.
        unsafe { self.status.GetHResult(value as u32) }.0
    }

    fn done(&self) -> u64 {
        // SAFETY: a live fence.
        unsafe { self.fence.GetCompletedValue() }
    }

    /// Runs `body` while a thread answers every unit handed out; how many.
    fn answering(&self, body: impl FnOnce()) -> usize {
        let stop = AtomicBool::new(false);
        std::thread::scope(|scope| {
            let thread = scope.spawn(|| {
                let mut answered = 0;
                while !stop.load(SeqCst) {
                    for unit in self.take(64) {
                        self.answer(&unit, 0);
                        answered += 1;
                    }
                    self.set(5);
                }
                answered
            });
            body();
            stop.store(true, SeqCst);
            thread.join().unwrap()
        })
    }
}

const CPU: StoredCodec = StoredCodec::Blocks;

/// One batch with units of both roads, into a buffer and a texture: its
/// status and fence wait for the answers, in any order, and every byte lands.
#[test]
fn a_batch_of_both_roads_ends_with_its_last_answer() {
    let _serial = serial();
    let p = Raw::new(crate::resource::tests::ring_test_device(), 6, RAW);
    let codec = GDeflate::load(Path::new(DLL_DIR), 1, Level::Default).unwrap();
    let buffer = default_buffer(&p.device, 2 * RAW as u64);
    let texture = texture_128(&p.device);
    assert!(!p.set(0) && p.take(4).is_empty(), "nothing waits");
    p.enqueue(0, CPU, RAW, Target::Buffer { resource: &buffer, offset: 0 });
    p.enqueue(1, StoredCodec::GDeflate, RAW, Target::Buffer { resource: &buffer, offset: RAW as u64 });
    p.enqueue(2, CPU, RAW, Target::Subresources { resource: &texture, first: 0, count: 1 });
    p.close(1);
    assert!(p.set(10_000));
    std::thread::sleep(SETTLE);
    let first = p.take(1);
    assert!(p.set(0), "set as long as a unit waits");
    let second = p.take(8);
    assert_eq!((first.len(), second.len(), p.set(0)), (1, 1, false), "the GPU's unit is not handed out");
    let unit = first[0];
    assert_eq!((u64::from(unit.format), unit.src_size, unit.dst_size), (FORMAT_CPU, u64::from(p.entries[0].1), RAW as u64));
    assert_eq!(unit.flags, DEST_IN_UPLOAD_HEAP, "write-combined memory");
    p.unpack(&codec, &second[0]);
    std::thread::sleep(SETTLE);
    assert_eq!((p.hresult(1), p.done()), (E_PENDING, 0), "one answer is not there");
    p.unpack(&codec, &unit);
    super::lane::wait_passed(&p.fence, 1).unwrap();
    assert_eq!(p.hresult(1), 0);
    let got = bytes(&p.device, &buffer, 2 * RAW);
    assert!(got[..RAW] == image(0)[..] && got[RAW..] == image(1)[..]);
    assert!(texture_bytes(&p.device, &texture) == image(2), "the texture's bytes");
}

/// A failed answer is the status of its batch and of no other.
#[test]
fn a_failed_answer_fails_its_batch_alone() {
    let _serial = serial();
    let p = Raw::new(crate::resource::tests::ring_test_device(), 2, RAW);
    let buffer = default_buffer(&p.device, RAW as u64);
    let target = Target::Buffer { resource: &buffer, offset: 0 };
    p.enqueue(0, CPU, RAW, target);
    p.enqueue(1, CPU, RAW, target);
    p.close(1);
    p.enqueue(0, StoredCodec::GDeflate, RAW, target);
    p.close(2);
    assert!(p.set(10_000));
    std::thread::sleep(SETTLE);
    let units = p.take(8);
    assert_eq!(units.len(), 2);
    p.answer(&units[1], FAILED);
    p.answer(&units[0], 0);
    super::lane::wait_passed(&p.fence, 2).unwrap();
    assert_eq!((p.hresult(1), p.hresult(2)), (FAILED, 0));
}

/// Units not answered hold the staging memory, and with it a load of another
/// queue that needs some; the answers free it. An enqueue never blocks.
#[test]
fn units_not_answered_hold_the_staging_of_every_queue() {
    let _serial = serial();
    const BIG: usize = 256 << 10;
    const LOADS: usize = 1000;
    let p = Raw::new(crate::resource::tests::ring_test_device(), 1, BIG);
    let buffer = default_buffer(&p.device, BIG as u64);
    for _ in 0..LOADS {
        p.enqueue(0, CPU, BIG, Target::Buffer { resource: &buffer, offset: 0 });
    }
    p.close(1);
    assert!(p.set(10_000));
    std::thread::sleep(3 * SETTLE);
    let held = p.take(LOADS);
    assert_eq!(held.len(), STAGING as usize / BIG, "what the staging holds");

    let beside = p.dir.path().join("beside");
    std::fs::create_dir(&beside).unwrap();
    let (path, entries) = pack(&beside, 1, RAW);
    let file = p.storage.open_file(&path).unwrap();
    let load = Load { file, offset: entries[0].0, stored_len: entries[0].1, raw_len: RAW as u32, codec: StoredCodec::GDeflate, dst: Dst::Buffer { offset: 0 } };
    let value = p.storage.load(&load, Target::of(&buffer, load.dst)).unwrap();
    p.storage.flush();
    std::thread::sleep(2 * SETTLE);
    assert_eq!(p.storage.completed(LoadLane::Buffers), Ok(0), "it waits for room");

    for unit in &held {
        p.answer(unit, 0);
    }
    let rest = p.answering(|| {
        super::lane::wait_passed(&p.fence, 1).unwrap();
        p.storage.wait(LoadLane::Buffers, value).unwrap();
    });
    assert_eq!((held.len() + rest, p.hresult(1)), (LOADS, 0));
}

/// `Close` needs whoever answers: the threads must outlive every queue. What
/// was not handed out by then is cancelled.
#[test]
fn close_waits_for_the_answers() {
    let _serial = serial();
    const BIG: usize = 256 << 10;
    let p = Raw::new(crate::resource::tests::ring_test_device(), 1, BIG);
    let buffer = default_buffer(&p.device, BIG as u64);
    for _ in 0..1000 {
        p.enqueue(0, CPU, BIG, Target::Buffer { resource: &buffer, offset: 0 });
    }
    p.close(1);
    assert!(p.set(10_000));
    let closed = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            p.end();
            closed.store(true, SeqCst);
        });
        std::thread::sleep(2 * SETTLE);
        assert!(!closed.load(SeqCst), "units stand without an answer");
        let answered = p.answering(|| while !closed.load(SeqCst) { std::thread::sleep(Duration::from_millis(1)) });
        assert!(answered >= 1 && answered < 1000, "{answered}");
    });
    assert!(p.take(8).is_empty());
}

/// A device that goes: the fence says so, answers are still taken, units are
/// still handed out, and `Close` returns once they are answered.
#[test]
fn a_lost_device_still_takes_answers() {
    let _serial = serial();
    // A device of the test's own: the shared one stays alive.
    let p = Raw::new(crate::texture::gpu_detile::tests::create_warp_device(), 1, RAW);
    let codec = GDeflate::load(Path::new(DLL_DIR), 1, Level::Default).unwrap();
    let buffer = default_buffer(&p.device, RAW as u64);
    let target = Target::Buffer { resource: &buffer, offset: 0 };
    for _ in 0..3 {
        p.enqueue(0, CPU, RAW, target);
    }
    p.close(1);
    assert!(p.set(10_000));
    std::thread::sleep(SETTLE);
    let held = p.take(2);
    // SAFETY: a live device.
    unsafe { p.device.cast::<ID3D12Device5>().unwrap().RemoveDevice() };
    assert_eq!(p.done(), u64::MAX);
    for unit in &held {
        p.unpack(&codec, unit);
    }
    let more = p.answering(|| {
        p.enqueue(0, CPU, RAW, target);
        p.close(2);
        std::thread::sleep(SETTLE);
        p.end();
    });
    assert!(more >= 1, "the unit left is handed out");
}
