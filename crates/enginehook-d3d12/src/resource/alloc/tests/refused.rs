//! Requests on a device whose `CreateHeap` refuses the calls a test names.
//! WARP with
//! one method replaced; it answers as ever on every other thread.

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use enginehook_core::budget::MemoryUsage;
use windows::Win32::Foundation::{E_INVALIDARG, E_OUTOFMEMORY};
use windows::Win32::Graphics::Direct3D12::{
    D3D12_HEAP_DESC, D3D12_RESOURCE_DESC, D3D12_RESOURCE_DIMENSION_TEXTURE2D, D3D12_RESOURCE_FLAG_NONE, D3D12_RESOURCE_STATE_COMMON,
    ID3D12Device, ID3D12Device_Vtbl,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_BC1_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::System::Memory::{PAGE_PROTECTION_FLAGS, PAGE_READWRITE, VirtualProtect};
use windows::core::{GUID, HRESULT, Interface};

use super::super::build_blocks::BUILD_BLOCK_BYTES;
use super::super::reserve_thread::FIRST_TEXTURES;
use super::super::heaps::{PlacedResource, SizeClass, pool_block_bytes, pool_index};
use super::super::{ALLOC_HEAP_CREATE, Allocator, AllocatorConfig, HeapCategory, HeapKind};
use crate::device::DeviceInfo;
use crate::resource::buffer::buffer_desc;
use crate::resource::alloc::commit_limit::tests::LEFT;
use crate::resource::release::Releaser;

const MIB: u64 = 1 << 20;
const BLOCK: u64 = 16 * MIB;
/// More than any pool of [`BLOCK`] takes.
const OWN: u64 = 32 * MIB;

type CreateHeap = unsafe extern "system" fn(*mut c_void, *const D3D12_HEAP_DESC, *const GUID, *mut *mut c_void) -> HRESULT;

thread_local! {
    /// The answers of this thread's next calls; past them the device's own.
    static ANSWERS: RefCell<Vec<HRESULT>> = const { RefCell::new(Vec::new()) };
    static CALLS: Cell<u32> = const { Cell::new(0) };
}
static OWN_CREATE: OnceLock<CreateHeap> = OnceLock::new();

unsafe extern "system" fn create_heap(this: *mut c_void, desc: *const D3D12_HEAP_DESC, id: *const GUID, out: *mut *mut c_void) -> HRESULT {
    CALLS.set(CALLS.get() + 1);
    let answer = ANSWERS.with_borrow_mut(|a| if a.is_empty() { None } else { Some(a.remove(0)) });
    match answer {
        Some(refused) => refused,
        // SAFETY: the caller's arguments, handed to the method they were for.
        None => unsafe { OWN_CREATE.get().expect("set before the table")(this, desc, id, out) },
    }
}

/// Replaces the one method in the runtime's own table, never in a copy: the
/// device is every test's (Direct3D has one for each adapter), the interfaces after
/// `ID3D12Device` go on in the same table, and DirectStorage calls those too.
fn device() -> ID3D12Device {
    static ONCE: Mutex<bool> = Mutex::new(false);
    let device = crate::resource::tests::ring_test_device();
    let mut done = ONCE.lock().unwrap();
    if !std::mem::replace(&mut *done, true) {
        // The table is replaced for the rest of the process: so long the device lives.
        std::mem::forget(device.clone());
        // SAFETY: a live COM object: its first word is its table, of which
        // each entry is a method; one is replaced by a function of the same
        // signature, which hands on every call it has no answer for.
        unsafe {
            let table = *device.as_raw().cast::<*mut usize>();
            let at = table.add(std::mem::offset_of!(ID3D12Device_Vtbl, CreateHeap) / 8);
            let _ = OWN_CREATE.set(std::mem::transmute::<usize, CreateHeap>(at.read()));
            let mut old = PAGE_PROTECTION_FLAGS(0);
            VirtualProtect(at.cast(), 8, PAGE_READWRITE, &mut old).unwrap();
            at.write(create_heap as *const () as usize);
            VirtualProtect(at.cast(), 8, old, &mut old).unwrap();
        }
    }
    device
}

fn allocator() -> Arc<Allocator> {
    let device = device();
    let info = DeviceInfo::from_device(&device).unwrap();
    Arc::new(Allocator::new(device, &info, AllocatorConfig { block_bytes: BLOCK }).unwrap())
}

/// Runs `make` with the next heaps refused so; its answer and its calls.
fn refusing<T>(answers: &[HRESULT], make: impl FnOnce() -> T) -> (T, u32) {
    ANSWERS.set(answers.to_vec());
    CALLS.set(0);
    let made = make();
    ANSWERS.take();
    (made, CALLS.get())
}

fn buffer(a: &Allocator, bytes: u64) -> PlacedResource {
    request(a, bytes).unwrap()
}

fn request(a: &Allocator, bytes: u64) -> Result<PlacedResource, enginehook_contract::refusal::Refusal> {
    let desc = buffer_desc(bytes, D3D12_RESOURCE_FLAG_NONE);
    a.create_placed_resource(HeapKind::Default, &desc, D3D12_RESOURCE_STATE_COMMON, None)
}

fn buffers(size: SizeClass) -> usize {
    pool_index(HeapKind::Default, HeapCategory::Buffers, size)
}

fn block_bytes(size: SizeClass) -> u64 {
    pool_block_bytes(BLOCK, (HeapKind::Default, HeapCategory::Buffers, size))
}

fn empties(a: &Allocator) -> u32 {
    (0..a.pool_count()).map(|i| a.pool(i).empty_blocks()).sum()
}

#[test]
fn a_heap_refused_once_is_made_after_the_empty_blocks_went_back() {
    let a = allocator();
    let used = buffer(&a, 4096);
    let used_heap = used.allocation.heap().unwrap().as_raw();
    a.free_placed(buffer(&a, MIB)).unwrap();
    a.give_build_blocks(vec![a.take_build_block(BUILD_BLOCK_BYTES).unwrap()]);
    assert_eq!((empties(&a), a.idle_build_bytes()), (1, BUILD_BLOCK_BYTES));
    let (made, calls) = refusing(&[E_OUTOFMEMORY], || buffer(&a, OWN));
    assert_eq!(calls, 2, "one more try");
    assert_eq!((empties(&a), a.idle_build_bytes()), (0, 0), "nothing unused is kept");
    assert_eq!(a.local_bytes(), block_bytes(SizeClass::Small) + OWN, "what is used, and the new heap");
    assert_eq!(a.pool(buffers(SizeClass::Small)).blocks(), 1);
    assert_eq!(used.allocation.heap().unwrap().as_raw(), used_heap);
    a.free_placed(made).unwrap();
    a.free_placed(used).unwrap();
}

#[test]
fn a_heap_refused_twice_is_the_stop_it_was() {
    let a = allocator();
    let used = buffer(&a, 4096);
    for bytes in [OWN, MIB] {
        let (made, calls) = refusing(&[E_OUTOFMEMORY; 3], || request(&a, bytes));
        assert_eq!((made.err(), calls), (Some(ALLOC_HEAP_CREATE), 2), "{bytes}: one more try and no third");
    }
    assert_eq!(a.local_bytes(), block_bytes(SizeClass::Small), "the used block stays, a refused heap counts nowhere");
    a.free_placed(used).unwrap();
}

/// With less left to promise than the heap takes, the page file may still
/// grow: the request is asked again, and only as long as that is the reason.
#[test]
fn a_heap_past_the_commit_limit_is_asked_again_for_a_while() {
    let a = allocator();
    LEFT.set(Some(OWN - 1));
    let (made, calls) = refusing(&[E_OUTOFMEMORY; 5], || request(&a, OWN));
    assert_eq!((made.is_ok(), calls), (true, 6));
    a.free_placed(made.unwrap()).unwrap();
    let (made, calls) = refusing(&[E_OUTOFMEMORY, E_OUTOFMEMORY, E_INVALIDARG], || request(&a, OWN));
    assert_eq!((made.err(), calls), (Some(ALLOC_HEAP_CREATE), 3), "another reason ends it");
    let from = std::time::Instant::now();
    let (made, calls) = refusing(&[E_OUTOFMEMORY; 100], || request(&a, OWN));
    assert_eq!(made.err(), Some(ALLOC_HEAP_CREATE), "the stop it was");
    assert!((3..=42).contains(&calls), "{calls}");
    assert!(from.elapsed() >= enginehook_contract::commit_wait::MOST);
    LEFT.set(Some(OWN));
    let (made, calls) = refusing(&[E_OUTOFMEMORY; 3], || request(&a, OWN));
    assert_eq!((made.err(), calls), (Some(ALLOC_HEAP_CREATE), 2), "enough to promise: no wait");
    LEFT.set(None);
    assert_eq!(a.local_bytes(), 0);
}

#[test]
fn any_other_error_gives_nothing_back_and_is_not_tried_again() {
    let a = allocator();
    a.free_placed(buffer(&a, MIB)).unwrap();
    let (made, calls) = refusing(&[E_INVALIDARG], || request(&a, OWN));
    assert_eq!((made.err(), calls), (Some(ALLOC_HEAP_CREATE), 1));
    assert_eq!(empties(&a), 1);
    assert!(!a.refusal_to_tell(), "it says nothing about room");
    // Refused for memory first, for another reason then: that stop.
    let (made, calls) = refusing(&[E_OUTOFMEMORY, E_INVALIDARG], || request(&a, OWN));
    assert_eq!((made.err(), calls), (Some(ALLOC_HEAP_CREATE), 2));
}

/// A releaser whose thread frees what it is given into `a`, held back until
/// `go`; the allocator settles with it.
fn releaser(a: &Arc<Allocator>, go: &Arc<AtomicBool>) -> Releaser<PlacedResource> {
    let (into, go) = (Arc::downgrade(a), Arc::clone(go));
    let releaser = Releaser::spawn("test-release", move |item| {
        while !go.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(1));
        }
        into.upgrade().expect("the test holds it").free_placed(item).unwrap();
    })
    .unwrap();
    a.settle_with(releaser.settler());
    releaser
}

#[test]
fn what_is_on_its_way_out_is_waited_for_and_serves_the_request() {
    let a = allocator();
    let go = Arc::new(AtomicBool::new(false));
    let releaser = releaser(&a, &go);
    // Fill one block, hand all of it to the release thread.
    let all: Vec<_> = (0..block_bytes(SizeClass::Medium) / MIB).map(|_| buffer(&a, MIB)).collect();
    assert_eq!(a.pool(buffers(SizeClass::Medium)).blocks(), 1);
    releaser.queue(all);
    let open = std::thread::spawn({
        let go = Arc::clone(&go);
        move || {
            std::thread::sleep(Duration::from_millis(50));
            go.store(true, Ordering::Release);
        }
    });
    let (made, calls) = refusing(&[E_OUTOFMEMORY; 2], || buffer(&a, MIB));
    assert_eq!(calls, 1, "the emptied block of its own pool serves it: Windows is not asked again");
    assert_eq!(releaser.backlog(), 0);
    open.join().unwrap();
    a.free_placed(made).unwrap();
    // With the releaser gone there is nothing to wait for.
    drop(releaser);
    assert_eq!(a.free_unused(None).released, 0);
}

#[test]
fn the_reserve_does_without_and_makes_nothing_until_the_refusal_is_told() {
    let a = allocator();
    let (i, bytes) = (buffers(SizeClass::Small), block_bytes(SizeClass::Small));
    let fill = || a.fill(i, HeapKind::Default, HeapCategory::Buffers, bytes, 2);
    assert_eq!(refusing(&[E_OUTOFMEMORY; 3], fill), (false, 1), "no second try");
    assert!(!a.refusal_to_tell(), "nobody waited for that heap");
    let (made, _) = refusing(&[E_OUTOFMEMORY], || buffer(&a, OWN));
    assert!(a.refusal_to_tell());
    assert_eq!(refusing(&[], fill), (false, 0), "what was given back is the request's");
    // A reading that failed tells nothing.
    assert_eq!(a.tell_refusals(|| Err::<(), _>(1)), Err(1));
    assert!(a.refusal_to_tell());
    // One that comes while the gauge is told is told next.
    a.tell_refusals(|| {
        a.free_placed(refusing(&[E_OUTOFMEMORY], || buffer(&a, OWN)).0).unwrap();
        Ok::<_, ()>(())
    })
    .unwrap();
    assert!(a.refusal_to_tell());
    a.tell_refusals(|| Ok::<_, ()>(())).unwrap();
    assert!(!a.refusal_to_tell());
    assert_eq!(refusing(&[], fill), (true, 2));
    a.free_placed(made).unwrap();
}

#[test]
fn refused_threads_take_turns_and_all_end() {
    let a = allocator();
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                for _ in 0..20 {
                    let (made, _) = refusing(&[E_OUTOFMEMORY], || buffer(&a, OWN));
                    a.free_placed(buffer(&a, MIB)).unwrap();
                    a.free_placed(made).unwrap();
                }
            });
        }
    });
    a.free_unused(None);
    assert_eq!(a.local_bytes(), 0, "every heap is accounted back");
}

/// The shortest levels of a streamed texture, as the title's lowest level has.
fn shortest_texture(a: &Allocator) -> PlacedResource {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: 128,
        Height: 128,
        DepthOrArraySize: 1,
        MipLevels: 6,
        Format: DXGI_FORMAT_BC1_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        ..Default::default()
    };
    a.create_placed_resource(HeapKind::Default, &desc, D3D12_RESOURCE_STATE_COMMON, None).unwrap()
}

/// A card on which Windows has no memory for one more heap: the frame's first
/// loads find the block that was kept for them, and once it is taken nothing
/// says that there is one until the reserve could make it again.
#[test]
fn the_shortest_textures_find_their_block_when_windows_gives_no_heap() {
    let a = allocator();
    let (class, category, size) = FIRST_TEXTURES;
    let (i, bytes) = (pool_index(class, category, size), pool_block_bytes(BLOCK, FIRST_TEXTURES));
    let fill = || a.fill(i, class, category, bytes, 1);
    assert!(!a.first_texture_block_ready(), "nothing was kept yet");
    assert_eq!(refusing(&[], fill), (true, 1));
    assert!(a.first_texture_block_ready());
    let (loads, calls) = refusing(&[E_OUTOFMEMORY; 4], || (0..128).map(|_| shortest_texture(&a)).collect::<Vec<_>>());
    assert_eq!(calls, 0, "a frame's first loads ask Windows for nothing");
    assert_eq!(loads[0].allocation.category(), category, "the pool the title's textures go to");
    assert!(!a.first_texture_block_ready(), "the kept block was taken");
    assert_eq!(refusing(&[E_OUTOFMEMORY], fill), (false, 1));
    assert!(!a.first_texture_block_ready(), "refused: the next loads wait");
    assert_eq!(refusing(&[], fill), (true, 1), "the next tick");
    assert!(a.first_texture_block_ready());
    for load in loads {
        a.free_placed(load).unwrap();
    }
}
