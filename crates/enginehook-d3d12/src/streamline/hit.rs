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

use std::sync::atomic::{AtomicBool, Ordering::*};
use std::sync::{Mutex, MutexGuard, PoisonError};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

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
const SIZE: u32 = 129;
/// So many upscales may pass without a new one before it counts no more.
const FRESH: u64 = 4;
/// So many upscales a buffer of another size is kept for the lists that use it.
const RETIRED: u64 = 24;
/// The words before the distances.
const HEADER: u64 = 16;

static CODE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/rr_hit_keep.dxil"));

static READY: AtomicBool = AtomicBool::new(false);

struct Kit {
    device: ID3D12Device,
    root: ID3D12RootSignature,
    pipeline: ID3D12PipelineState,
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
    // SAFETY: the container includes its root signature.
    let root: ID3D12RootSignature = hr(Step::Pipeline, unsafe { device.CreateRootSignature(0, CODE) })?;
    let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
        // SAFETY: a borrow the description never releases.
        pRootSignature: std::mem::ManuallyDrop::new(Some(unsafe { ID3D12RootSignature::from_raw(root.as_raw()) })),
        CS: D3D12_SHADER_BYTECODE { pShaderBytecode: CODE.as_ptr().cast(), BytecodeLength: CODE.len() },
        ..Default::default()
    };
    // SAFETY: a complete description.
    let pipeline: ID3D12PipelineState = hr(Step::Pipeline, unsafe { device.CreateComputePipelineState(&desc) })?;
    *kit() = Some(Kit { device: device.clone(), root, pipeline, buffer: None, old: Vec::new(), upscales: 0, kept: None });
    READY.store(true, Release);
    Ok(())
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
    fn a_distance_counts_for_a_few_upscales() {
        assert!(!fresh(None, 1));
        assert!(fresh(Some(3), 4) && fresh(Some(3), 7));
        assert!(!fresh(Some(3), 8));
    }
}
