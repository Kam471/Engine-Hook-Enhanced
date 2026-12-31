//! Units unpacked by our threads: the work by size and by failure (no device's
//! queue), and whole loads through DirectStorage on the software adapter.

use std::path::Path;

use enginehook_cache::blocks::{BLOCK, Order, encode_blocks};
use enginehook_cache::{Codec, GDeflate, Level};
use enginehook_contract::plan::{Dst, Load, LoadLane, StoredCodec};
use windows::Win32::Graphics::Direct3D12::{ID3D12Device, ID3D12Resource};

use super::super::tests::{DLL_DIR, STAGING, default_buffer, serial, texture_128};
use super::super::tests_again::{bytes, texture_bytes};
use super::super::{GpuStorage, Options, REQUEST_FAILED, Target, lane};
use super::*;

const BLOCKS: StoredCodec = StoredCodec::Blocks;

/// Three threads, whatever the PC of the test has.
fn road() -> Options {
    Options { cpu_threads: 3, ..Options::default() }
}

const ORDERS: [Order; 3] = [Order::Plain, Order::Bytes16, Order::Halves8];

/// Bytes that shrink, but not to nothing; in the order of a seed's place in
/// [`ORDERS`] more than in the others.
fn image(seed: usize, len: usize) -> Vec<u8> {
    let noise = |i: usize| (i as u32 ^ seed as u32).wrapping_mul(0x9E37_79B9) >> 24;
    let at = |i: usize| match ORDERS[seed % 3] {
        Order::Plain => ((i * 31 + seed * 7) ^ (i >> 7).wrapping_mul(seed + 3)) as u32,
        Order::Bytes16 => if i % 2 == 0 { noise(i) } else { (i % 16 + (i >> 12)) as u32 },
        Order::Halves8 => if i % 8 < 4 { (i % 8 * (seed + 1) + (i >> 9)) as u32 } else { noise(i) },
    };
    (0..len).map(|i| at(i) as u8).collect()
}

#[test]
fn the_images_take_the_order_of_their_seed() {
    for (seed, order) in ORDERS.into_iter().enumerate() {
        let unit = encode_blocks(&image(seed, 300_000), BLOCK, order).unwrap();
        assert_eq!(Blocks::of(&unit).unwrap().order(), order);
    }
}

#[test]
fn two_to_four_threads() {
    assert_eq!([1, 4, 8, 12, 16, 24, 64].map(threads), [2, 2, 2, 3, 4, 4, 4]);
}

/// A thread's work without its thread: `stored` as the runtime hands it out.
/// The answer and the bytes.
fn worked(shared: &Shared, stored: &[u8], raw_len: usize) -> (HRESULT, Vec<u8>) {
    let (mut out, mut room) = (vec![0u8; raw_len], Vec::new());
    let unit = CustomRequest {
        id: 7,
        format: ffi::FORMAT_CPU as u8,
        _reserved: [0; 3],
        flags: 0,
        src_size: stored.len() as u64,
        src: stored.as_ptr(),
        dst_size: raw_len as u64,
        dst: out.as_mut_ptr(),
    };
    let mut answer = begin(shared, &unit, &mut room);
    while let Some((large, at)) = shared.claim() {
        assert!(answer.is_none(), "one answer, and the last block gives it");
        answer = large.step(at, &mut room);
    }
    (answer.expect("an answer"), out)
}

/// The state the threads share, on a real factory, with none started.
fn shared(storage: &GpuStorage) -> Shared {
    // SAFETY: plain creation.
    let event = || Event(unsafe { CreateEventW(None, true, false, None) }.unwrap());
    let queue = Mutex::new(storage.common.factory.cast().unwrap());
    Shared { queue, large: Mutex::default(), more: event(), stop: event() }
}

#[test]
fn units_of_every_size_unpack() {
    let _serial = serial();
    let device = crate::resource::tests::ring_test_device();
    let storage = GpuStorage::open(Path::new(DLL_DIR), &device, STAGING, 128).unwrap();
    let shared = shared(&storage);
    // Around a block, and large to small.
    for len in [3 << 20, 1, 255, 4096, BLOCK - 1, BLOCK, BLOCK + 1, 2 * BLOCK, (1 << 20) + 1] {
        let raw = image(len, len);
        for order in ORDERS {
            let (answer, out) = worked(&shared, &encode_blocks(&raw, BLOCK, order).unwrap(), len);
            assert!(answer == HRESULT(0) && out == raw, "{order:?} {len}: {answer:?}");
        }
    }
}

#[test]
fn damage_and_a_wrong_length_each_have_their_answer() {
    let _serial = serial();
    let device = crate::resource::tests::ring_test_device();
    let storage = GpuStorage::open(Path::new(DLL_DIR), &device, STAGING, 128).unwrap();
    let shared = shared(&storage);
    for len in [5000, 700_000] {
        let packed = encode_blocks(&image(1, len), BLOCK, Order::Plain).unwrap();
        let answer = |bytes: &[u8], len| worked(&shared, bytes, len).0;
        assert_eq!((answer(&packed, len + 1), answer(&packed, len - 1)), (LENGTH, LENGTH));
        for at in [0, 5, packed.len() / 2, packed.len() - 1] {
            let mut bad = packed.clone();
            bad[at] ^= 1;
            assert_eq!(answer(&bad, len), DAMAGED, "one bit of byte {at}");
        }
        assert_eq!(answer(&packed[..packed.len() - 1], len), DAMAGED, "cut short");
        assert_eq!(answer(&packed, len), HRESULT(0), "the next unit is served");
    }
    assert_eq!((answer_of(enginehook_cache::lz4::DECODE_FAILED), answer_of(ORDER_UNKNOWN)), (NOT_UNPACKED, UNKNOWN));
    assert_eq!(guarded(|| panic!("a defect")), Err(NOT_UNPACKED), "a panic is an answer too");
}

/// A block that fails makes the unit fail, once, when its last block ends.
#[test]
fn a_large_unit_with_one_bad_block_fails_once() {
    let raw = image(3, 3 * BLOCK);
    let mut packed = encode_blocks(&raw, BLOCK, Order::Bytes16).unwrap();
    let middle = packed.len() / 2;
    packed[middle] ^= 1;
    let mut out = vec![0u8; raw.len()];
    // SAFETY: `out` is as long as the unit and outlives it.
    let unit = unsafe { Large::new(1, Blocks::of(packed.leak()).unwrap(), out.as_mut_ptr()) };
    let mut room = Vec::new();
    let answers: Vec<_> = std::iter::from_fn(|| unit.claim()).map(|at| unit.step(at, &mut room)).collect();
    assert_eq!(answers, [None, None, Some(DAMAGED)]);
}

/// A pack that holds units in both forms, and what they unpack to.
struct Bench {
    device: ID3D12Device,
    storage: GpuStorage,
    file: u32,
    /// Each unit as blocks and as GDeflate.
    units: Vec<([Load; 2], Vec<u8>)>,
    _dir: tempfile::TempDir,
}

impl Bench {
    fn new(sizes: &[usize], options: Options) -> Self {
        Self::damaged(sizes, options, usize::MAX)
    }

    /// A pack whose unit `bad` has a changed byte in its blocks.
    fn damaged(sizes: &[usize], options: Options, bad: usize) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let gdeflate = GDeflate::load(Path::new(DLL_DIR), 1, Level::Default).unwrap();
        let (mut pack, mut units) = (Vec::new(), Vec::new());
        for (seed, &len) in sizes.iter().enumerate() {
            let raw = image(seed, len);
            let mut packed = [encode_blocks(&raw, BLOCK, ORDERS[seed % 3]).unwrap(), Vec::new()];
            gdeflate.compress(&raw, &mut packed[1]).unwrap();
            if seed == bad {
                *packed[0].last_mut().unwrap() ^= 1;
            }
            let loads = [(0, BLOCKS), (1, StoredCodec::GDeflate)].map(|(at, codec): (usize, _)| {
                pack.resize(pack.len().next_multiple_of(4096), 0);
                let offset = pack.len() as u64;
                pack.extend_from_slice(&packed[at]);
                Load { file: 0, offset, stored_len: packed[at].len() as u32, raw_len: len as u32, codec, dst: Dst::Buffer { offset: 0 } }
            });
            units.push((loads, raw));
        }
        let path = dir.path().join("units.bin");
        std::fs::write(&path, &pack).unwrap();
        let device = crate::resource::tests::ring_test_device();
        let storage = GpuStorage::open_with(Path::new(DLL_DIR), &device, STAGING, 128, options).unwrap();
        let file = storage.open_file(&path).unwrap();
        Self { device, storage, file, units, _dir: dir }
    }

    /// Loads unit `at`, stored as `codec`, into `resource` at `dst`.
    fn load(&self, at: usize, resource: &ID3D12Resource, dst: Dst, codec: StoredCodec) -> Result<u64, Refusal> {
        let unit = self.units[at].0[usize::from(codec != BLOCKS)];
        self.storage.load(&Load { file: self.file, dst, ..unit }, Target::of(resource, dst))
    }
}

/// Many small units at once, more than the threads and the open batch, of both
/// kinds in the same batches, into buffers and a texture.
#[test]
fn many_small_units_of_both_kinds_land() {
    let _serial = serial();
    const LOADS: usize = 600;
    const ROOM: usize = 64 << 10;
    let sizes: Vec<usize> = (0..40).map(|i| 1 + i * 1600).chain([ROOM]).collect();
    let bench = Bench::new(&sizes, road());
    let buffer = default_buffer(&bench.device, (LOADS * ROOM) as u64);
    let mut last = 0;
    for i in 0..LOADS {
        // Every third one on the card.
        let codec = if i % 3 == 0 { StoredCodec::GDeflate } else { BLOCKS };
        last = bench.load(i % 40, &buffer, Dst::Buffer { offset: (i * ROOM) as u64 }, codec).unwrap();
        if i % 50 == 49 {
            bench.storage.flush();
        }
    }
    let texture = texture_128(&bench.device);
    let mips = bench.load(40, &texture, Dst::Texture { first: 0, count: 1, top: 0 }, BLOCKS).unwrap();
    bench.storage.wait(LoadLane::Buffers, last).unwrap();
    bench.storage.wait(LoadLane::Textures, mips).unwrap();
    let got = bytes(&bench.device, &buffer, LOADS * ROOM);
    for i in 0..LOADS {
        let raw = &bench.units[i % 40].1;
        assert!(got[i * ROOM..][..raw.len()] == raw[..], "load {i}");
    }
    assert!(texture_bytes(&bench.device, &texture) == bench.units[40].1, "the texture");
}

/// Large units, several at once, beside small ones; some on the card.
#[test]
fn large_units_are_shared_by_the_threads() {
    let _serial = serial();
    let sizes = [9 << 20, 100, (2 << 20) + 5, 64 << 10, 5 << 20, 300 << 10];
    let bench = Bench::new(&sizes, road());
    let buffer = default_buffer(&bench.device, 4 * (17 << 20));
    let mut last = 0;
    let places: Vec<(usize, usize)> = (0..24).scan(0, |at, i| { let from = *at; *at += sizes[i % 6]; Some((i % 6, from)) }).collect();
    for &(unit, at) in &places {
        let codec = if at % 5 == 0 { StoredCodec::GDeflate } else { BLOCKS };
        last = bench.load(unit, &buffer, Dst::Buffer { offset: at as u64 }, codec).unwrap();
    }
    bench.storage.wait(LoadLane::Buffers, last).unwrap();
    let got = bytes(&bench.device, &buffer, 4 * (17 << 20));
    for (unit, at) in places {
        assert!(got[at..at + sizes[unit]] == bench.units[unit].1[..], "unit {unit} at {at}");
    }
}

/// The storage goes while units wait: the queues close first, their units are
/// answered, then the threads end. A hang here fails the run by its time.
#[test]
fn the_end_comes_while_units_wait() {
    let _serial = serial();
    for loads in [1, 400] {
        let bench = Bench::new(&[1 << 20], road());
        let buffer = default_buffer(&bench.device, 1 << 20);
        for _ in 0..loads {
            bench.load(0, &buffer, Dst::Buffer { offset: 0 }, BLOCKS).unwrap();
        }
        bench.storage.flush();
        drop(bench.storage);
    }
}

/// Damaged on disk: the batch fails, is read once more by the same threads, and
/// stops by name. Nothing of it is proven.
#[test]
fn a_damaged_unit_is_read_twice_and_stops_by_name() {
    let _serial = serial();
    let bench = Bench::damaged(&[4096, 4096], road(), 1);
    let buffer = default_buffer(&bench.device, 8192);
    let good = bench.load(0, &buffer, Dst::Buffer { offset: 0 }, BLOCKS).unwrap();
    bench.storage.flush();
    let bad = bench.load(1, &buffer, Dst::Buffer { offset: 4096 }, BLOCKS).unwrap();
    bench.storage.flush();
    lane::wait_passed(bench.storage.fence(LoadLane::Buffers), bad).unwrap();
    assert_eq!(bench.storage.proven(LoadLane::Buffers), good);
    let stop = std::panic::catch_unwind(AssertUnwindSafe(|| bench.storage.wait(LoadLane::Buffers, bad))).expect_err("failed twice: a stop");
    let line = stop.downcast_ref::<String>().cloned().unwrap_or_default();
    assert!(line.contains(REQUEST_FAILED.name()) && line.contains("0x80070017"), "{line}");
    assert_eq!(bench.storage.proven_seen(LoadLane::Buffers), good);
}

/// A storage opened without the threads: a load for them is refused, it takes no
/// other road.
#[test]
fn without_threads_a_load_for_them_is_refused() {
    let _serial = serial();
    let bench = Bench::new(&[4096], Options { cpu_threads: 0, ..Options::default() });
    let buffer = default_buffer(&bench.device, 4096);
    assert_eq!(bench.load(0, &buffer, Dst::Buffer { offset: 0 }, BLOCKS), Err(CPU_NONE));
    assert_eq!(bench.storage.completed(LoadLane::Buffers), Ok(0));
    let value = bench.load(0, &buffer, Dst::Buffer { offset: 0 }, StoredCodec::GDeflate).unwrap();
    bench.storage.wait(LoadLane::Buffers, value).unwrap();
}

/// Not a check: how long a frame's units take from the submit to their proof,
/// by threads, on an idle PC and with every processor taken at the title's own
/// priority. On the software adapter, whose copies are in the figure too.
#[test]
#[ignore = "a measure: takes every processor for a minute"]
fn how_long_the_units_of_a_frame_take() {
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    let _serial = serial();
    let logical = std::thread::available_parallelism().unwrap().get();
    // A usual frame of units up to 256 KiB, a heavy one, and a heavy one of every size.
    let frames: [(&str, Vec<usize>); 3] = [
        ("35 of 40 KiB", vec![40 << 10; 35]),
        ("100 of 60 KiB", vec![60 << 10; 100]),
        ("60 of 40 KiB, 14 of 1 MiB", [vec![40 << 10; 60], vec![1 << 20; 14]].concat()),
    ];
    for busy in [false, true] {
        let stop = AtomicBool::new(false);
        std::thread::scope(|scope| {
            for _ in 0..if busy { logical } else { 0 } {
                scope.spawn(|| while !stop.load(Relaxed) { std::hint::spin_loop() });
            }
            for (name, sizes) in &frames {
                for count in [1, 2, 3, 4, 6] {
                    let bench = Bench::new(sizes, Options { cpu_threads: count, ..Options::default() });
                    let room: usize = sizes.iter().sum();
                    let buffer = default_buffer(&bench.device, room as u64);
                    let mut took: Vec<f64> = (0..60)
                        .map(|_| {
                            std::thread::sleep(std::time::Duration::from_millis(5));
                            let from = std::time::Instant::now();
                            let (mut at, mut last) = (0, 0);
                            for (unit, size) in sizes.iter().enumerate() {
                                last = bench.load(unit, &buffer, Dst::Buffer { offset: at }, BLOCKS).unwrap();
                                at += *size as u64;
                            }
                            bench.storage.flush();
                            bench.storage.wait(LoadLane::Buffers, last).unwrap();
                            from.elapsed().as_secs_f64() * 1e3
                        })
                        .collect();
                    took.sort_by(f64::total_cmp);
                    println!("busy={busy} {name}: {count} threads, median {:.1} ms, 95th {:.1}, most {:.1}", took[30], took[56], took[59]);
                }
            }
            stop.store(true, Relaxed);
        });
    }
}
