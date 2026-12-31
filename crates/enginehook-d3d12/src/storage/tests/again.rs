//! A batch that fails once: its second try, and that nothing at or behind it
//! counts before that succeeded. A failed read is made with a range past the
//! end of a short file; it heals when the file id names a whole one.

use enginehook_contract::plan::{Dst, Load, StoredCodec};
use windows::Win32::Graphics::Direct3D12::*;

use super::tests::{DLL_DIR, STAGING, default_buffer, pack, serial};
use super::*;

const RAW: usize = 64 << 10;

/// The bytes of a default buffer, copied out by the uploader.
pub(in crate::storage) fn bytes(device: &ID3D12Device, buffer: &ID3D12Resource, size: usize) -> Vec<u8> {
    copied(device, buffer, size, |list, to| {
        // SAFETY: both buffers outlive the recording.
        unsafe { list.CopyBufferRegion(to, 0, buffer, 0, size as u64) };
    })
}

/// The rows of `tests::texture_128`: 128 pixels of 4 bytes at a pitch of 512.
pub(in crate::storage) fn texture_bytes(device: &ID3D12Device, texture: &ID3D12Resource) -> Vec<u8> {
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_R8G8B8A8_UNORM;
    copied(device, texture, RAW, |list, to| {
        let place = |resource: &ID3D12Resource, kind, at| D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::ManuallyDrop::new(Some(resource.clone())), Type: kind, Anonymous: at };
        let rows = D3D12_SUBRESOURCE_FOOTPRINT { Format: DXGI_FORMAT_R8G8B8A8_UNORM, Width: 128, Height: 128, Depth: 1, RowPitch: 512 };
        let from = place(texture, D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 });
        let footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT { Offset: 0, Footprint: rows };
        let to = place(to, D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT, D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: footprint });
        // SAFETY: both resources outlive the recording.
        unsafe { list.CopyTextureRegion(&to, 0, 0, 0, &from, None) };
        drop(std::mem::ManuallyDrop::into_inner(from.pResource));
        drop(std::mem::ManuallyDrop::into_inner(to.pResource));
    })
}

/// `size` bytes of `src` through a readback buffer that `copy` fills.
fn copied(device: &ID3D12Device, src: &ID3D12Resource, size: usize, copy: impl Fn(&ID3D12GraphicsCommandList, &ID3D12Resource)) -> Vec<u8> {
    let readback = crate::resource::buffer::committed_buffer(device, D3D12_HEAP_TYPE_READBACK, D3D12_RESOURCE_STATE_COPY_DEST, size as u64, D3D12_RESOURCE_FLAG_NONE).unwrap();
    let up = crate::resource::tests::bound_uploader(device);
    let done = up
        .record(up.lease_for(src, crate::resource::upload::Region::WHOLE, crate::resource::upload::Class::Visible), |list| {
            copy(list.raw(), &readback);
            Ok(None)
        })
        .unwrap();
    up.wait_copy(done, 5_000).unwrap();
    let mut mapped: *mut c_void = std::ptr::null_mut();
    // SAFETY: a readback buffer of `size` bytes, its copy done.
    unsafe {
        readback.Map(0, Some(&D3D12_RANGE { Begin: 0, End: size }), Some(&mut mapped)).unwrap();
        let out = std::slice::from_raw_parts(mapped.cast::<u8>(), size).to_vec();
        readback.Unmap(0, None);
        out
    }
}

/// The image of entry `e` of [`pack`].
pub(in crate::storage) fn image(e: usize) -> Vec<u8> {
    (0..RAW).map(|i| (i * 31 + e * 7) as u8).collect()
}

struct Bench {
    device: ID3D12Device,
    storage: GpuStorage,
    /// The pack, a file too short for any read, and the pack 8 KiB later.
    whole: u32,
    broken: u32,
    shifted: u32,
    entries: Vec<(u64, u32)>,
    buffer: ID3D12Resource,
    _dir: tempfile::TempDir,
}

/// How much later the shifted file holds the pack: past the short file's end.
const SHIFT: u64 = 8192;

impl Bench {
    fn new(entries: usize, places: usize) -> Self {
        Self::on(crate::resource::tests::ring_test_device(), entries, places)
    }

    fn on(device: ID3D12Device, entries: usize, places: usize) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (path, entries) = pack(dir.path(), entries, RAW);
        let short = dir.path().join("short.bin");
        std::fs::write(&short, vec![0x5Au8; 16]).unwrap();
        let shifted = dir.path().join("shifted.bin");
        let mut moved = vec![0u8; SHIFT as usize];
        moved.extend_from_slice(&std::fs::read(&path).unwrap());
        std::fs::write(&shifted, &moved).unwrap();
        let storage = GpuStorage::open(Path::new(DLL_DIR), &device, STAGING, 128).unwrap();
        let [whole, broken, shifted] = [&path, &short, &shifted].map(|p| storage.open_file(p).unwrap());
        let buffer = default_buffer(&device, (RAW * places) as u64);
        Self { device, storage, whole, broken, shifted, entries, buffer, _dir: dir }
    }

    fn lane(&self) -> &Arc<Lane> {
        self.storage.lane(LoadLane::Buffers)
    }

    fn load(&self, entry: usize, at: usize, broken: bool) -> u64 {
        let (offset, stored_len) = self.entries[entry];
        let (file, offset) = if broken { (self.broken, offset + SHIFT) } else { (self.whole, offset) };
        let load = Load { file, offset, stored_len, raw_len: RAW as u32, codec: StoredCodec::GDeflate, dst: Dst::Buffer { offset: (at * RAW) as u64 } };
        self.storage.load(&load, Target::of(&self.buffer, load.dst)).unwrap()
    }

    /// The disk answers again: the short file's id names a whole one. The two
    /// change places: the short one stays open, as every file does, for
    /// DirectStorage's unread error record points to it.
    fn heal(&self) {
        self.storage.common.files.lock().unwrap().swap(self.broken as usize, self.shifted as usize);
    }
}

/// Four batches: a good one, one whose middle load cannot be read, a good one
/// behind it, and one still open when the failure is seen.
#[test]
fn a_batch_that_heals_on_its_second_try_counts_with_the_ones_behind_it() {
    let _serial = serial();
    let bench = Bench::new(4, 6);
    let (storage, lane) = (&bench.storage, bench.lane());
    assert_eq!(bench.load(0, 0, false), 1);
    storage.flush();
    assert_eq!([bench.load(1, 1, false), bench.load(2, 2, true), bench.load(3, 3, false)], [2; 3]);
    storage.flush();
    assert_eq!(bench.load(0, 4, false), 3);
    storage.flush();
    lane::wait_passed(&lane.fence, 3).unwrap();
    assert_eq!(bench.load(1, 5, false), 4, "a batch still open");
    bench.heal();

    assert_eq!(lane.landed(), 1, "neither the failed batch nor the good one behind it");
    assert_eq!(lane.lock().again, Some(2));
    assert!(lane.lock().open.is_none(), "the open batch ended first: its status is its own");
    storage.wait(LoadLane::Buffers, 2).unwrap();
    assert!(storage.proven(LoadLane::Buffers) >= 3, "the batch behind counts with it");
    assert_eq!(lane.lock().again, None);
    storage.wait(LoadLane::Buffers, 4).unwrap();

    let got = bytes(&bench.device, &bench.buffer, RAW * 6);
    for (at, entry) in [0, 1, 2, 3, 0, 1].into_iter().enumerate() {
        assert!(got[at * RAW..(at + 1) * RAW] == image(entry)[..], "the bytes at {at}");
    }
}

/// Two batches in a row fail once each: each has a second try, one after the
/// other on the one entry and fence, and a wait goes through both.
#[test]
fn two_failed_batches_take_turns() {
    let _serial = serial();
    let bench = Bench::new(2, 2);
    let (storage, lane) = (&bench.storage, bench.lane());
    for at in 0..2 {
        assert_eq!(bench.load(at, at, true), at as u64 + 1);
        storage.flush();
    }
    lane::wait_passed(&lane.fence, 2).unwrap();
    bench.heal();
    storage.wait(LoadLane::Buffers, 2).unwrap();
    assert_eq!((storage.proven(LoadLane::Buffers), lane.lock().again), (2, None));
    let got = bytes(&bench.device, &bench.buffer, RAW * 2);
    assert!(got[..RAW] == image(0)[..] && got[RAW..] == image(1)[..]);
}

/// The device goes between the read of the fence and the read of the status:
/// neither a second try nor the stop of a failed read, and a wait names the
/// device.
#[test]
fn a_lost_device_is_no_failed_read() {
    use windows::Win32::Graphics::Direct3D12::ID3D12Device5;
    let _serial = serial();
    for second in [false, true] {
        // A device of the test's own: the shared one stays alive.
        let bench = Bench::on(crate::texture::gpu_detile::tests::create_warp_device(), 1, 1);
        let lane = bench.lane();
        assert_eq!(bench.load(0, 0, true), 1);
        lane.flush();
        lane::wait_passed(&lane.fence, 1).unwrap();
        let on = second.then_some(1);
        if second {
            assert_eq!(lane.landed(), 0);
            lane::wait_passed(&lane.again.fence, 1).unwrap();
        }
        // SAFETY: a live device.
        unsafe { bench.device.cast::<ID3D12Device5>().unwrap().RemoveDevice() };
        let mut ordered = lane.lock();
        lane.retire_upto(&mut ordered, 1);
        assert_eq!((ordered.again, ordered.ledger.oldest()), (on, Some(1)), "nothing proven, nothing sent");
        drop(ordered);
        assert_eq!(bench.storage.wait(LoadLane::Buffers, 1), Err(FENCE_FAILED));
    }
}

/// A full status table whose oldest batch failed: the caller that waits for a
/// free entry waits for the second try, it does not stop.
#[test]
fn a_full_table_waits_for_the_second_try() {
    let _serial = serial();
    let bench = Bench::new(1, 128);
    let (storage, lane) = (&bench.storage, bench.lane());
    for at in 0..128 {
        assert_eq!(bench.load(0, at, at == 0), at as u64 + 1);
        storage.flush();
    }
    assert!(lane.lock().ledger.full(), "none is proven behind the failed one");
    lane::wait_passed(&lane.fence, 128).unwrap();
    bench.heal();
    assert_eq!(bench.load(0, 1, false), 129, "a free entry once the second try counted");
    storage.wait(LoadLane::Buffers, 129).unwrap();
}
