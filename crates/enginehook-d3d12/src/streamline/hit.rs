//! How far mirrored light went, kept for Ray Reconstruction.
//!
//! The title has it for a moment only: when the program that lays its
//! reflections over those of the frames before ([`RESOLVE`]) runs, one of the
//! textures it reads has the distance in red; later in the frame other
//! textures lie in the same memory. So a small pass of ours runs right behind
//! that dispatch ([`keep`], `shaders/rr_hit_keep.hlsl`) and writes the
//! distances into a buffer of ours. It reads the title's own descriptors in
//! the title's heap, on the title's list, where the title's program just read
//! them: no texture is looked up, held or given a barrier.
//!
//! The entries are those of Tequila v1.0.0's `rr_hit.rs` (GPL-3.0-or-later).
//! There is one buffer, not one a frame: the lists of a frame are recorded
//! beside each other, but the card runs the reflections before the upscaler,
//! so what the upscaler finds in it is always this frame's.
//!
//! With Beer's raw reflections [`RESOLVE`] does not run. What each ray met is
//! kept instead behind the programs that read the rays right after they were
//! traced ([`keep_raw`], `shaders/rr_hit_raw.hlsl`): a dispatch or, on this
//! title's usual path, a draw. Those places are Tequila v1.0.0's `raw.rs`.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::*};
use std::sync::{Mutex, MutexGuard, PoisonError};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

use crate::descriptor::raw_views::{View, lookup};
use crate::descriptor::{ENGINE_DESCRIPTOR_BYTES, identity};
use crate::error::{Error, Result, Step, hr};

/// The first eight bytes of the BLAKE3 of the program's container, as a pipeline's `reflection_pass`.
pub(crate) const RESOLVE: u64 = 0x7188_3e40_620a_567a;
/// The title's tables, by their root parameters: the one all its programs
/// share and the program's own.
pub(crate) const SHARED_TABLE: u32 = 0;
pub(crate) const OWN_TABLE: u32 = 1;
/// Where the distance is in its own table, and in the shared one the constants
/// that begin with how large the reflections are.
const DISTANCE: u32 = 2;
/// The programs behind the rays: a dispatch, or a draw by a vertex program
/// with one of two pixel programs; and where in their own table is how far the
/// rays went, and whose they are.
pub(crate) const BEHIND: u64 = 0x6338_1c32_50b2_87fa;
const BEHIND_VERTEX: u64 = 0x66d4_8483_2187_660b;
const BEHIND_PIXEL: [u64; 2] = [0xb0b1_3939_3368_8a5a, 0x791a_92af_b55b_daf6];
const TRACE: [u32; 2] = [2, 4];
const TRACE_DRAWN: [u32; 2] = [1, 4];
const SIZE: u32 = 129;
/// So many upscales may pass without a new one before it counts no more.
const FRESH: u64 = 4;
/// So many upscales a buffer of another size is kept for the lists that use it.
const RETIRED: u64 = 24;
/// The words before the distances.
const HEADER: u64 = 16;

static CODE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/rr_hit_keep.dxil"));

static RAW_CODE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/rr_hit_raw.dxil"));

static READY: AtomicBool = AtomicBool::new(false);
static RAW_KEPT: AtomicU64 = AtomicU64::new(0);

/// Whether a pipeline of these programs (as `reflection_pass` counts them) is
/// the drawn form of [`BEHIND`].
pub(crate) fn behind(vertex: u64, pixel: u64) -> bool {
    vertex == BEHIND_VERTEX && BEHIND_PIXEL.contains(&pixel)
}

/// How often the rays themselves were kept.
pub(super) fn raw_kept() -> u64 {
    RAW_KEPT.load(Relaxed)
}

struct Kit {
    device: ID3D12Device,
    root: ID3D12RootSignature,
    pipeline: ID3D12PipelineState,
    /// The pass for raw reflections, where they were asked for.
    raw: Option<(ID3D12RootSignature, ID3D12PipelineState)>,
    /// The frame whose rays were kept last.
    raw_frame: u64,
    buffer: Option<([u32; 2], ID3D12Resource)>,
    old: Vec<(u64, ID3D12Resource)>,
    /// Upscales so far, and how many there were at the last [`keep`].
    upscales: u64,
    kept: Option<u64>,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Kit {}

static KIT: Mutex<Option<Kit>> = Mutex::new(None);

fn kit() -> MutexGuard<'static, Option<Kit>> {
    KIT.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether what was kept at upscale `kept` still counts at `now`.
fn fresh(kept: Option<u64>, now: u64) -> bool {
    kept.is_some_and(|kept| now.saturating_sub(kept) <= FRESH)
}

/// The offsets in the title's heap of the two views, for tables that begin at
/// the byte offsets `shared` and `own` of a heap with `slots` views.
fn views(shared: u32, own: u32, slots: u32) -> Option<[u64; 2]> {
    let at = |table: u32, entry: u32| {
        let index = table / ENGINE_DESCRIPTOR_BYTES + entry;
        (table % ENGINE_DESCRIPTOR_BYTES == 0 && index < slots).then(|| u64::from(index) * u64::from(ENGINE_DESCRIPTOR_BYTES))
    };
    Some([at(own, DISTANCE)?, at(shared, SIZE)?])
}

/// Makes the pass, at device attachment. `ENGINEHOOK_RR_HIT_DISTANCE=0` leaves it out.
pub(super) fn prepare(device: &ID3D12Device) -> Result<()> {
    if std::env::var("ENGINEHOOK_RR_HIT_DISTANCE").as_deref() == Ok("0") {
        tracing::info!("Beer RR: reflection distances are switched off");
        return Ok(());
    }
    let (root, pipeline) = pass(device, CODE)?;
    let raw = super::raw_wanted().then(|| pass(device, RAW_CODE)).transpose().unwrap_or_else(|why| {
        tracing::warn!(%why, "Beer raw: the distances of raw reflections cannot be kept");
        None
    });
    *kit() = Some(Kit { device: device.clone(), root, pipeline, raw, raw_frame: 0, buffer: None, old: Vec::new(), upscales: 0, kept: None });
    READY.store(true, Release);
    Ok(())
}

fn pass(device: &ID3D12Device, code: &[u8]) -> Result<(ID3D12RootSignature, ID3D12PipelineState)> {
    // SAFETY: the container includes its root signature.
    let root: ID3D12RootSignature = hr(Step::Pipeline, unsafe { device.CreateRootSignature(0, code) })?;
    let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
        // SAFETY: a borrow the description never releases.
        pRootSignature: std::mem::ManuallyDrop::new(Some(unsafe { ID3D12RootSignature::from_raw(root.as_raw()) })),
        CS: D3D12_SHADER_BYTECODE { pShaderBytecode: code.as_ptr().cast(), BytecodeLength: code.len() },
        ..Default::default()
    };
    // SAFETY: a complete description.
    let pipeline: ID3D12PipelineState = hr(Step::Pipeline, unsafe { device.CreateComputePipelineState(&desc) })?;
    Ok((root, pipeline))
}

/// Whether distances are kept at all: one relaxed load for every dispatch.
#[inline]
pub(crate) fn watched() -> bool {
    READY.load(Relaxed)
}

fn between(buffer: &ID3D12Resource) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            // SAFETY: a borrowed pointer the barrier never releases.
            UAV: std::mem::ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER { pResource: unsafe { std::mem::transmute_copy(buffer) } }),
        },
    }
}

/// Records the pass, right behind the dispatch of [`RESOLVE`]; `shared` and
/// `own` are the byte offsets of its tables in the title's heap. `true`: the
/// caller binds the title's compute state again.
///
/// # Safety
/// `list` is open, has the title's heaps bound, and the last dispatch on it
/// read both tables.
pub(crate) unsafe fn keep(list: &ID3D12GraphicsCommandList, shared: u32, own: u32) -> bool {
    let Some(heap) = identity::get() else { return false };
    let Some(views) = views(shared, own, heap.plan().slots()) else { return false };
    let mut kit = kit();
    let Some(kit) = kit.as_mut() else { return false };
    // The rays themselves are better than what the title made of them.
    let frame = super::raw::opaque_frame();
    if frame != 0 && kit.raw_frame == frame {
        return false;
    }
    // (Made at the first upscale: only that knows how large the picture is.)
    let Some((size, buffer)) = &kit.buffer else { return false };
    let words = [size[0], size[1], size[0] * size[1], 0];
    let [distance, constants] = views.map(|at| D3D12_GPU_DESCRIPTOR_HANDLE { ptr: heap.gpu_start() + at });
    // SAFETY: by contract; the kit's objects live for the run, a buffer until
    // no list can use it.
    unsafe {
        list.SetComputeRootSignature(&kit.root);
        list.SetPipelineState(&kit.pipeline);
        list.SetComputeRoot32BitConstants(0, words.len() as u32, words.as_ptr().cast(), 0);
        list.SetComputeRootDescriptorTable(1, distance);
        list.SetComputeRootDescriptorTable(2, constants);
        list.SetComputeRootUnorderedAccessView(3, buffer.GetGPUVirtualAddress());
        list.Dispatch(size[0].div_ceil(8), size[1].div_ceil(8), 1);
        list.ResourceBarrier(&[between(buffer)]);
    }
    kit.kept = Some(kit.upscales);
    true
}

/// Records the pass for raw reflections, right behind the dispatch (`drawn`:
/// none) or the draw of [`BEHIND`]'s programs. `own`: the byte offset of their
/// own table; `drawn`: the size of the picture the draw covered from its top
/// left corner. `true`: the caller binds the title's state again.
///
/// # Safety
/// `list` is open, has the title's heaps bound, and its last work read the table.
pub(crate) unsafe fn keep_raw(list: &ID3D12GraphicsCommandList, own: u32, drawn: Option<[u32; 2]>) -> bool {
    let frame = super::raw::opaque_frame();
    if frame == 0 || !super::raw::selected(frame) || own % ENGINE_DESCRIPTOR_BYTES != 0 {
        return false;
    }
    let mut kit = kit();
    let Some(kit) = kit.as_mut() else { return false };
    let (Some((size, buffer)), Some(raw)) = (&kit.buffer, &kit.raw) else { return false };
    // Another picture's (a mirror's, a map's).
    if drawn.is_some_and(|drawn| drawn != *size) {
        return false;
    }
    let places = if drawn.is_some() { TRACE_DRAWN } else { TRACE };
    let first = own / ENGINE_DESCRIPTOR_BYTES;
    let Some(heap) = identity::get().filter(|heap| heap.plan().fits(first, 5)) else { return false };
    let seen = places.map(|entry| lookup(own, entry));
    let good = rays_as_known(seen, *size);
    static CONTRACT: AtomicU64 = AtomicU64::new(0);
    let mask = 1u64 << (u32::from(drawn.is_some()) * 2 + u32::from(good));
    if CONTRACT.fetch_or(mask, Relaxed) & mask == 0 {
        tracing::info!(frame, drawn = drawn.is_some(), picture = ?size, views = ?seen, good, "Beer raw: the rays' distances and owners");
    }
    let Some(enhanced) = list.cast::<ID3D12GraphicsCommandList7>().ok().filter(|_| good) else { return false };
    let words = [size[0], size[1], size[0] * size[1], frame as u32];
    let [far, owner] = places.map(|entry| D3D12_GPU_DESCRIPTOR_HANDLE {
        ptr: heap.gpu_start() + u64::from(first + entry) * u64::from(ENGINE_DESCRIPTOR_BYTES),
    });
    // What reads them may be a pixel program: the title waits for the rays before
    // that, not before a dispatch.
    let ready = D3D12_GLOBAL_BARRIER {
        SyncBefore: if drawn.is_some() { D3D12_BARRIER_SYNC_ALL_SHADING } else { D3D12_BARRIER_SYNC_COMPUTE_SHADING },
        SyncAfter: D3D12_BARRIER_SYNC_COMPUTE_SHADING,
        AccessBefore: D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
        AccessAfter: D3D12_BARRIER_ACCESS_SHADER_RESOURCE | D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
    };
    let group = D3D12_BARRIER_GROUP {
        Type: D3D12_BARRIER_TYPE_GLOBAL,
        NumBarriers: 1,
        Anonymous: D3D12_BARRIER_GROUP_0 { pGlobalBarriers: &ready },
    };
    // SAFETY: as in [`keep`]; the views are what the program declares.
    unsafe {
        enhanced.Barrier(&[group]);
        store(list, raw, words, [far, owner], buffer);
    }
    kit.kept = Some(kit.upscales);
    kit.raw_frame = frame;
    RAW_KEPT.fetch_add(1, Relaxed);
    true
}

/// Runs `rr_hit_raw.hlsl` on two tables that each begin with one of its views.
///
/// # Safety
/// `list` is open; what is bound can be read there and stays until it has run.
unsafe fn store(
    list: &ID3D12GraphicsCommandList,
    (root, pipeline): &(ID3D12RootSignature, ID3D12PipelineState),
    words: [u32; 4],
    [far, owner]: [D3D12_GPU_DESCRIPTOR_HANDLE; 2],
    buffer: &ID3D12Resource,
) {
    // SAFETY: by contract.
    unsafe {
        list.SetComputeRootSignature(root);
        list.SetPipelineState(pipeline);
        list.SetComputeRoot32BitConstants(0, words.len() as u32, words.as_ptr().cast(), 0);
        list.SetComputeRootDescriptorTable(1, far);
        list.SetComputeRootDescriptorTable(2, owner);
        list.SetComputeRootUnorderedAccessView(3, buffer.GetGPUVirtualAddress());
        list.Dispatch(words[0].div_ceil(8), words[1].div_ceil(8), 1);
        list.ResourceBarrier(&[between(buffer)]);
    }
}

/// Whether the two views are a distance and an owner for every pixel.
fn rays_as_known(seen: [Option<View>; 2], picture: [u32; 2]) -> bool {
    let whole = |v: &View| (0..2).all(|i| [v.width, v.height][i].checked_sub(picture[i]).is_some_and(|more| more < 64));
    let [Some(far), Some(owner)] = seen else { return false };
    !far.uav && !owner.uav
        && far.format == DXGI_FORMAT_R16G16_FLOAT.0
        && owner.format == DXGI_FORMAT_R32_UINT.0
        && [far.width, far.height] == [owner.width, owner.height]
        && whole(&far)
}

/// The address of the buffer for the passes that ask what each pixel's ray was
/// (its first words say of which frame it is); `None`: there is none so large.
pub(super) fn rays(size: [u32; 2]) -> Option<u64> {
    let kit = kit();
    let (_, buffer) = kit.as_ref()?.buffer.as_ref().filter(|(of, _)| *of == size)?;
    // SAFETY: a live buffer.
    Some(unsafe { buffer.GetGPUVirtualAddress() })
}

/// The address of the distances for the picture of `size` whose upscale is
/// recorded into `list` now; `None`: there are none.
///
/// # Safety
/// `list` is open.
pub(super) unsafe fn take(list: &ID3D12GraphicsCommandList, size: [u32; 2]) -> Result<Option<u64>> {
    let mut kit = kit();
    let Some(kit) = kit.as_mut() else { return Ok(None) };
    kit.upscales += 1;
    let now = kit.upscales;
    kit.old.retain(|(since, _)| now - since < RETIRED);
    if kit.buffer.as_ref().is_none_or(|(of, _)| *of != size) {
        let made = make(&kit.device, HEADER + 4 * u64::from(size[0]) * u64::from(size[1]))?;
        if let Some((_, old)) = kit.buffer.replace((size, made)) {
            kit.old.push((now, old));
        }
        kit.kept = None;
    }
    let Some((_, buffer)) = kit.buffer.as_ref().filter(|_| fresh(kit.kept, now)) else { return Ok(None) };
    // SAFETY: by contract; a live buffer.
    unsafe {
        list.ResourceBarrier(&[between(buffer)]);
        Ok(Some(buffer.GetGPUVirtualAddress()))
    }
}

fn make(device: &ID3D12Device, bytes: u64) -> Result<ID3D12Resource> {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: bytes,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
        ..Default::default()
    };
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: complete descriptions and an out slot.
    hr(Step::CommittedResource, unsafe {
        device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut made)
    })?;
    made.ok_or(Error::Unsupported { step: Step::CommittedResource, shape: "rr-hit-buffer" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_views_are_found_in_their_tables_or_not_at_all() {
        assert_eq!(views(0, 3200, 4096), Some([3200 + 64, 129 * 32]));
        assert_eq!(views(320, 0, 4096), Some([64, 139 * 32]));
        assert_eq!(views(1, 0, 4096), None, "no table begins inside a view");
        assert_eq!(views(0, 0, 129), None, "past the end of the heap");
        assert_eq!(views(u32::MAX - 31, 0, 4096), None);
    }

    #[test]
    fn rays_are_kept_only_from_what_they_are_known_to_be() {
        let far = View { id: 1, format: DXGI_FORMAT_R16G16_FLOAT.0, width: 1706, height: 960, uav: false };
        let owner = View { id: 2, format: DXGI_FORMAT_R32_UINT.0, ..far };
        let picture = [1706, 960];
        assert!(rays_as_known([Some(far), Some(owner)], picture));
        assert!(!rays_as_known([Some(owner), Some(far)], picture));
        assert!(!rays_as_known([Some(far), None], picture));
        assert!(!rays_as_known([Some(View { width: 853, height: 480, ..far }), Some(View { width: 853, height: 480, ..owner })], picture));
        assert!(!rays_as_known([Some(far), Some(View { uav: true, ..owner })], picture));
        assert!(behind(BEHIND_VERTEX, BEHIND_PIXEL[1]) && !behind(BEHIND_VERTEX, RESOLVE) && !behind(BEHIND_PIXEL[0], BEHIND_VERTEX));
    }

    #[test]
    fn what_each_ray_was_is_kept() {
        use crate::streamline::card_tests::Bench;
        const N: u32 = 8;
        const READ: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;
        let bench = Bench::software();
        let device = &bench.device;
        let raw = pass(device, RAW_CODE).unwrap();
        // Half floats: 2, none, nothing met, endless; and the words of a ray, of one left out, of a
        // sample without a ray, and of nobody.
        let far = bench.texture([N; 2], DXGI_FORMAT_R16G16_FLOAT, D3D12_RESOURCE_FLAG_NONE, READ);
        bench.fill(&far, READ, |x, _| u32::from([0x4000u16, 0, 0xBC00, 0x7C00][(x % 4) as usize]).to_le_bytes());
        let owner = bench.texture([N; 2], DXGI_FORMAT_R32_UINT, D3D12_RESOURCE_FLAG_NONE, READ);
        bench.fill(&owner, READ, |_, y| [0x8000_0001u32, 0xA000_0001, 1, u32::MAX][(y % 4) as usize].to_le_bytes());
        let buffer = make(device, HEADER + 4 * u64::from(N * N)).unwrap();
        let desc = D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, NumDescriptors: 2, Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, NodeMask: 0 };
        // SAFETY: live objects, entries inside the heap; all of it lives until the bench has waited.
        unsafe {
            let heap: ID3D12DescriptorHeap = device.CreateDescriptorHeap(&desc).unwrap();
            let step = device.GetDescriptorHandleIncrementSize(desc.Type);
            for (i, texture) in [&far, &owner].into_iter().enumerate() {
                device.CreateShaderResourceView(texture, None, D3D12_CPU_DESCRIPTOR_HANDLE { ptr: heap.GetCPUDescriptorHandleForHeapStart().ptr + i * step as usize });
            }
            let tables = [0, 1].map(|i| D3D12_GPU_DESCRIPTOR_HANDLE { ptr: heap.GetGPUDescriptorHandleForHeapStart().ptr + i * u64::from(step) });
            bench.run(|list| {
                list.SetDescriptorHeaps(&[Some(heap.clone())]);
                store(list, &raw, [N, N, N * N, 9], tables, &buffer);
            });
        }
        let words = bench.words(&buffer, 4 + (N * N) as usize);
        assert_eq!(words[..4], [N, N, 1, 9]);
        let row = |y: u32| [0, 1, 2, 3].map(|x| f32::from_bits(words[(4 + y * N + x) as usize]));
        assert_eq!(row(0), [2.0, -1.0, 65504.0, -1.0]);
        assert_eq!(row(1), [-2.0; 4]);
        assert_eq!(row(2), [-3.0; 4]);
        assert_eq!(row(3), [0.0; 4]);
    }

    #[test]
    fn a_distance_counts_for_a_few_upscales() {
        assert!(!fresh(None, 1));
        assert!(fresh(Some(3), 4) && fresh(Some(3), 7));
        assert!(!fresh(Some(3), 8));
    }
}
