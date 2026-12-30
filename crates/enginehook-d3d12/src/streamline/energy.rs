//! Raw sample handoff for the direct or GPU-predicated full-grid resolves of
//! solid things ([`record`]) and of water and glass ([`record_layer`]).
//! The original title dispatch runs first. A missing contract leaves it intact.
//! Use the already bound heap and its still-live views. Never follow a recorded
//! resource address. How the samples are weighed: `energy.hlsl`.
//! `ENGINEHOOK_RAW_WEIGHT=0` leaves the weighing out, `ENGINEHOOK_RAW_LAYERS=0`
//! water and glass as the title makes them.
use crate::descriptor::{
    identity,
    raw_views::{View, lookup},
};
use crate::error::{Error, Result, Step, hr};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::*};
use windows::Win32::Graphics::{Direct3D12::*, Dxgi::Common::*};
use windows::core::Interface;
static EXTENT: AtomicU64 = AtomicU64::new(0);
static RECORDED: AtomicU64 = AtomicU64::new(0);
static HIT: AtomicU64 = AtomicU64::new(0);
static RESOLVES: AtomicU64 = AtomicU64::new(0);
static ELIGIBLE: AtomicU64 = AtomicU64::new(0);
static DISPATCHES: AtomicU64 = AtomicU64::new(0);
static MATCHED: AtomicU64 = AtomicU64::new(0);
static CLOSED: AtomicU64 = AtomicU64::new(0);
static AFTER_CLAIM: AtomicU64 = AtomicU64::new(0);
static BAD_WORD: AtomicU64 = AtomicU64::new(0);
pub(crate) fn note_resolve(eligible: bool) {
    RESOLVES.fetch_add(1, Relaxed);
    if eligible {
        ELIGIBLE.fetch_add(1, Relaxed);
    }
}
pub(super) fn report() {
    tracing::info!(
        resolves = RESOLVES.load(Relaxed),
        eligible = ELIGIBLE.load(Relaxed),
        dispatches = DISPATCHES.load(Relaxed),
        matched = MATCHED.load(Relaxed),
        packed = HIT.load(Relaxed),
        layers = LAID.load(Relaxed),
        rays = super::hit::raw_kept(),
        closed = CLOSED.load(Relaxed),
        after_claim = AFTER_CLAIM.load(Relaxed),
        bad_word = BAD_WORD.load(Relaxed),
        "Beer raw: opaque path counts"
    );
}
static CONTRACT: AtomicU64 = AtomicU64::new(0);
static KIT: OnceLock<Option<Kit>> = OnceLock::new();
pub(super) fn render(size: [u32; 2]) {
    EXTENT.store((u64::from(size[0]) << 32) | u64::from(size[1]), Release);
}
pub(super) fn recorded(frame: u64) -> bool {
    frame > 0 && RECORDED.load(Acquire) == frame
}
fn refuse(shape: &'static str) -> Error {
    Error::Unsupported {
        step: Step::Pipeline,
        shape,
    }
}
struct Kit {
    root: ID3D12RootSignature,
    pipeline: ID3D12PipelineState,
    /// Water's and glass's; none: the title's own stay.
    layers: Option<(ID3D12RootSignature, ID3D12PipelineState)>,
    latch: ID3D12Resource,
}

/// The programs that lay reflections over those before: of water, and of glass.
pub(crate) const LAYERS: [u64; 2] = [0x441c_0b39_40dd_fa2d, 0x1069_ceb5_74bc_92ca];
/// The entries of their own table: samples, whose they are, and the two
/// targets, of which one may be missing.
const LAYER_VIEWS: [u32; 4] = [9, 5, 10, 11];
static LAID: AtomicU64 = AtomicU64::new(0);
static LAYER_CONTRACT: AtomicU64 = AtomicU64::new(0);

/// The entries of the title's shared table: the frame's constants, the scales
/// of light, and how bright the picture is.
const FRAME_ENTRY: u32 = 129;
const SCALES_ENTRY: u32 = 22;
const EXPOSURE_ENTRY: u32 = 86;
/// Bits of `energy.hlsl`'s flags.
const WEIGH: u32 = 1;
const HAS_RAYS: u32 = 2;

fn not_switched_off(name: &'static str, seen: &'static OnceLock<bool>) -> bool {
    *seen.get_or_init(|| std::env::var(name).as_deref() != Ok("0"))
}
fn weighs() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    not_switched_off("ENGINEHOOK_RAW_WEIGHT", &ON)
}
fn lays() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    not_switched_off("ENGINEHOOK_RAW_LAYERS", &ON)
}

fn range(kind: D3D12_DESCRIPTOR_RANGE_TYPE, register: u32, offset: u32) -> D3D12_DESCRIPTOR_RANGE {
    D3D12_DESCRIPTOR_RANGE {
        RangeType: kind,
        NumDescriptors: 1,
        BaseShaderRegister: register,
        OffsetInDescriptorsFromTableStart: offset,
        ..Default::default()
    }
}
fn table(ranges: &[D3D12_DESCRIPTOR_RANGE]) -> D3D12_ROOT_PARAMETER {
    D3D12_ROOT_PARAMETER {
        ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
        Anonymous: D3D12_ROOT_PARAMETER_0 {
            DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                NumDescriptorRanges: ranges.len() as u32,
                pDescriptorRanges: ranges.as_ptr(),
            },
        },
        ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
    }
}
fn words(count: u32) -> D3D12_ROOT_PARAMETER {
    D3D12_ROOT_PARAMETER {
        ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
        Anonymous: D3D12_ROOT_PARAMETER_0 {
            Constants: D3D12_ROOT_CONSTANTS { ShaderRegister: 0, RegisterSpace: 0, Num32BitValues: count },
        },
        ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
    }
}
fn buffer(register: u32) -> D3D12_ROOT_PARAMETER {
    D3D12_ROOT_PARAMETER {
        ParameterType: D3D12_ROOT_PARAMETER_TYPE_UAV,
        Anonymous: D3D12_ROOT_PARAMETER_0 {
            Descriptor: D3D12_ROOT_DESCRIPTOR { ShaderRegister: register, RegisterSpace: 0 },
        },
        ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
    }
}
/// A program of ours and its root signature.
fn pass(device: &ID3D12Device, code: &[u8], parameters: &[D3D12_ROOT_PARAMETER]) -> Result<(ID3D12RootSignature, ID3D12PipelineState)> {
    let desc = D3D12_ROOT_SIGNATURE_DESC {
        NumParameters: parameters.len() as u32,
        pParameters: parameters.as_ptr(),
        ..Default::default()
    };
    let mut blob = None;
    // SAFETY: a complete description that lives for the call.
    hr(Step::Pipeline, unsafe {
        D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1_0, &mut blob, None)
    })?;
    let blob = blob.ok_or(refuse("rr-opaque-root"))?;
    // SAFETY: the blob's own bytes.
    let bytes = unsafe { std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize()) };
    // SAFETY: a live device and a serialized signature.
    let root: ID3D12RootSignature = hr(Step::Pipeline, unsafe { device.CreateRootSignature(0, bytes) })?;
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
// Allow an indirect replay only with a plain DISPATCH signature. The original
// GPU argument and count buffers remain untouched. Zero work must do nothing.
static PLAIN: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<usize>>> =
    std::sync::LazyLock::new(|| Default::default());
pub(crate) fn note_signature(id: usize, plain: bool) {
    if !super::raw_wanted() {
        return;
    }
    let mut set = PLAIN.lock().unwrap_or_else(|e| e.into_inner());
    if plain {
        set.insert(id);
    } else {
        set.remove(&id);
    }
}
pub(crate) struct Indirect<'a> {
    pub signature: &'a ID3D12CommandSignature,
    pub arguments: &'a ID3D12Resource,
    pub offset: u64,
    pub count: Option<&'a ID3D12Resource>,
    pub count_offset: u64,
}
impl Kit {
    /// Binds the program of solid things.
    ///
    /// # Safety
    /// `list` is open, and what is bound stays until it has run.
    unsafe fn solid(&self, list: &ID3D12GraphicsCommandList, [own, shared]: [D3D12_GPU_DESCRIPTOR_HANDLE; 2], constants: [u32; 8], latch: u64, rays: u64) {
        // SAFETY: by contract.
        unsafe {
            list.SetComputeRootSignature(&self.root);
            list.SetPipelineState(&self.pipeline);
            list.SetComputeRootDescriptorTable(0, own);
            list.SetComputeRoot32BitConstants(1, constants.len() as u32, constants.as_ptr().cast(), 0);
            list.SetComputeRootUnorderedAccessView(2, latch);
            list.SetComputeRootDescriptorTable(3, shared);
            list.SetComputeRootUnorderedAccessView(4, rays);
        }
    }
    fn latch_at(&self) -> u64 {
        // SAFETY: a live buffer.
        unsafe { self.latch.GetGPUVirtualAddress() }
    }
    fn create(device: &ID3D12Device) -> Result<Kit> {
        const SRV: D3D12_DESCRIPTOR_RANGE_TYPE = D3D12_DESCRIPTOR_RANGE_TYPE_SRV;
        const UAV: D3D12_DESCRIPTOR_RANGE_TYPE = D3D12_DESCRIPTOR_RANGE_TYPE_UAV;
        const CBV: D3D12_DESCRIPTOR_RANGE_TYPE = D3D12_DESCRIPTOR_RANGE_TYPE_CBV;
        let own = [range(SRV, 0, 6), range(SRV, 2, 12), range(UAV, 0, 15), range(UAV, 1, 17)];
        let shared = [range(SRV, 3, EXPOSURE_ENTRY), range(SRV, 4, SCALES_ENTRY), range(CBV, 1, FRAME_ENTRY)];
        let code = include_bytes!(concat!(env!("OUT_DIR"), "/energy.dxil"));
        let (root, pipeline) = pass(device, code, &[table(&own), words(8), buffer(2), table(&shared), buffer(3)])?;
        let [samples, owners, first, second] = LAYER_VIEWS;
        let own = [range(SRV, 0, samples), range(SRV, 1, owners), range(UAV, 0, first), range(UAV, 1, second)];
        let code = include_bytes!(concat!(env!("OUT_DIR"), "/raw_layers.dxil"));
        let layers = pass(device, code, &[table(&own), words(4), buffer(2)])
            .map_err(|why| tracing::warn!(%why, "Beer raw: water and glass stay as the title makes them"))
            .ok();

        let heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_DEFAULT,
            CreationNodeMask: 1,
            VisibleNodeMask: 1,
            ..Default::default()
        };
        let buffer = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: 4096,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let mut latch: Option<ID3D12Resource> = None;
        // SAFETY: one committed GPU-only buffer, retained for the life of the device.
        hr(Step::CommittedResource, unsafe {
            device.CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &buffer,
                D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                None,
                &mut latch,
            )
        })?;
        Ok(Kit {
            root,
            pipeline,
            layers,
            latch: latch.ok_or(refuse("rr-energy-latch"))?,
        })
    }
}
fn match_set(input: View, first: View, second: View, render: [u32; 2]) -> bool {
    !input.uav
        && input.format == DXGI_FORMAT_R11G11B10_FLOAT.0
        && input.id != 0
        && input.id != first.id
        && input.id != second.id
        && first.uav
        && second.uav
        && first.format == DXGI_FORMAT_R32_UINT.0
        && second.format == first.format
        && render[0] >= 320
        && render[1] >= 180
        && render.iter().all(|&n| n <= 8192)
        && [input, first, second].iter().all(|v| v.id != 0 && covers(v, render))
}
fn covers(v: &View, render: [u32; 2]) -> bool {
    v.width >= render[0] && v.height >= render[1] && v.width - render[0] < 64 && v.height - render[1] < 64
}
/// Which targets of a layer are there (bit 0, bit 1), if all of it is what it is known to be.
fn layer_set(views: [Option<View>; 4], render: [u32; 2]) -> Option<u32> {
    let [samples, owners, first, second] = views;
    let (samples, owners) = (samples?, owners?);
    let good = render[0] >= 320 && render[1] >= 180 && render.iter().all(|&n| n <= 8192)
        && !samples.uav && [DXGI_FORMAT_R11G11B10_FLOAT.0, DXGI_FORMAT_R16G16B16A16_FLOAT.0].contains(&samples.format)
        && !owners.uav && owners.format == DXGI_FORMAT_R32_UINT.0
        && [samples, owners].iter().all(|v| v.id != 0 && covers(v, render));
    let target = |v: Option<View>| {
        v.is_some_and(|v| v.uav && v.format == DXGI_FORMAT_R32_UINT.0 && covers(&v, render) && ![0, samples.id, owners.id].contains(&v.id))
    };
    let outputs = u32::from(target(first)) | u32::from(target(second)) << 1;
    (good && outputs != 0).then_some(outputs)
}
fn uav_fence(list: &ID3D12GraphicsCommandList7) {
    let barrier = D3D12_GLOBAL_BARRIER {
        SyncBefore: D3D12_BARRIER_SYNC_COMPUTE_SHADING,
        SyncAfter: D3D12_BARRIER_SYNC_COMPUTE_SHADING,
        AccessBefore: D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
        AccessAfter: D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
    };
    let group = D3D12_BARRIER_GROUP {
        Type: D3D12_BARRIER_TYPE_GLOBAL,
        NumBarriers: 1,
        Anonymous: D3D12_BARRIER_GROUP_0 {
            pGlobalBarriers: &barrier,
        },
    };
    // SAFETY: one complete group on the open native list.
    unsafe { list.Barrier(&[group]) };
}
pub(crate) fn record(
    list: &ID3D12GraphicsCommandList,
    word: u32,
    shared: Option<u32>,
    groups: [u32; 3],
    indirect: Option<Indirect<'_>>,
) -> bool {
    DISPATCHES.fetch_add(1, Relaxed);
    let frame = super::raw::opaque_frame();
    if frame == 0 {
        CLOSED.fetch_add(1, Relaxed);
        return false;
    }
    let token = super::numbers::being_drawn();
    if token == 0 {
        AFTER_CLAIM.fetch_add(1, Relaxed);
    }
    if (token != 0 && token != frame) || word % 32 != 0 || groups.contains(&0) || groups[2] != 1 {
        BAD_WORD.fetch_add(1, Relaxed);
        return false;
    }
    if let Some(ref args) = indirect
        && !plain(args)
    {
        enginehook_telemetry::once! {tracing::warn!("Beer raw: unsupported indirect signature");}
        return false;
    }
    let Some(heap) = identity::get() else {
        return false;
    };
    if !heap.plan().fits(word / 32, 18) {
        return false;
    }
    let extent = EXTENT.load(Acquire);
    let render = [(extent >> 32) as u32, extent as u32];
    let views = [6, 15, 17].map(|offset| lookup(word, offset));
    let ok = match views {
        [Some(i), Some(f), Some(s)] => match_set(i, f, s, render),
        _ => false,
    };
    if ok {
        MATCHED.fetch_add(1, Relaxed);
    }
    let enabled = super::raw::selected(frame);
    let mask = 1u64 << ((enabled as u8) * 2 + ok as u8);
    if CONTRACT.fetch_or(mask, Relaxed) & mask == 0 {
        tracing::info!(
            frame,
            word,
            enabled,
            ?render,
            ?groups,
            ?views,
            ok,
            "Beer raw: opaque texture contract"
        );
    }
    if !ok || !enabled || recorded(frame) {
        return false;
    }
    let [Some(_), Some(f), Some(s)] = views else {
        return false;
    };
    let Ok(enhanced) = list.cast::<ID3D12GraphicsCommandList7>() else {
        return false;
    };
    let Some(kit) = kit(list) else {
        return false;
    };
    // The shared table, where all three entries of it lie in the heap.
    let shared = shared.filter(|word| word % 32 == 0 && heap.plan().fits(word / 32, FRAME_ENTRY + 1));
    let Some(shared) = shared else {
        enginehook_telemetry::once! {tracing::warn!("Beer raw: the title's shared table is not where it was looked for");}
        return false;
    };
    let rays = super::hit::rays(render);
    // Pipeline creation and lookup can overlap PresentX. Recheck the scope
    // and all live slots immediately before touching the command list.
    if frame != super::raw::opaque_frame()
        || !super::raw::selected(frame)
        || recorded(frame)
        || EXTENT.load(Acquire) != extent
        || [6, 15, 17].map(|offset| lookup(word, offset)) != views
    {
        return false;
    }
    let flags = if weighs() { WEIGH } else { 0 } | if rays.is_some() { HAS_RAYS } else { 0 };
    let constants = [render[0], render[1], u32::from(f.id != s.id), 0u32, frame as u32, flags, 0, 0];
    let [own, shared] = [word, shared].map(|at| D3D12_GPU_DESCRIPTOR_HANDLE { ptr: heap.gpu_start() + u64::from(at) });
    let latch = kit.latch_at() + (frame % 256) * 16;
    uav_fence(&enhanced);
    // SAFETY: the verified descriptors in the console list's visible heap
    // have the expected view types, bounds and formats. Keep the same heap.
    unsafe {
        kit.solid(list, [own, shared], constants, latch, rays.unwrap_or(latch));
        run(list, || uav_fence(&enhanced), indirect, render.map(|n| n.div_ceil(16)));
    }
    uav_fence(&enhanced);
    RECORDED.store(frame, Release);
    let hits = HIT.fetch_add(1, Relaxed) + 1;
    if hits <= 3 || hits.is_multiple_of(60) {
        tracing::info!(
            frame,
            hits,
            ?render,
            "Beer raw: packed opaque samples recorded"
        );
    }
    true
}

fn plain(args: &Indirect<'_>) -> bool {
    PLAIN.lock().unwrap_or_else(|e| e.into_inner()).contains(&(args.signature.as_raw() as usize))
}

fn kit(list: &ID3D12GraphicsCommandList) -> Option<&'static Kit> {
    KIT.get_or_init(|| {
        let mut device: Option<ID3D12Device> = None;
        // SAFETY: GetDevice gives us a new reference to the active device.
        unsafe { list.GetDevice(&mut device) }.ok()?;
        Kit::create(&device?)
            .map_err(|e| tracing::warn!(?e, "Beer raw: energy PSO unavailable"))
            .ok()
    })
    .as_ref()
}

/// Binds the program of water and glass.
///
/// # Safety
/// `list` is open, and what is bound stays until it has run.
unsafe fn layer(list: &ID3D12GraphicsCommandList, (root, pipeline): &(ID3D12RootSignature, ID3D12PipelineState), own: D3D12_GPU_DESCRIPTOR_HANDLE, constants: [u32; 4], latch: u64) {
    // SAFETY: by contract.
    unsafe {
        list.SetComputeRootSignature(root);
        list.SetPipelineState(pipeline);
        list.SetComputeRootDescriptorTable(0, own);
        list.SetComputeRoot32BitConstants(1, constants.len() as u32, constants.as_ptr().cast(), 0);
        list.SetComputeRootUnorderedAccessView(2, latch);
    }
}

/// Dispatches the bound program, whose constants are parameter 1 with the
/// phase as the fourth: where the card counted the title's groups, only if it
/// counted any.
///
/// # Safety
/// `list` is open and holds the program, its root signature and arguments.
unsafe fn run(list: &ID3D12GraphicsCommandList, fence: impl Fn(), indirect: Option<Indirect<'_>>, groups: [u32; 2]) {
    // SAFETY: by contract; the title's own, still live arguments.
    unsafe {
        if let Some(arg) = indirect {
            // First clear, then let the same GPU-side indirect work set a
            // per-frame marker. Never read unmapped samples on zero groups.
            list.SetComputeRoot32BitConstant(1, 1, 3);
            list.Dispatch(1, 1, 1);
            fence();
            list.SetComputeRoot32BitConstant(1, 2, 3);
            list.ExecuteIndirect(arg.signature, 1, arg.arguments, arg.offset, arg.count, arg.count_offset);
            fence();
            list.SetComputeRoot32BitConstant(1, 3, 3);
        }
        list.Dispatch(groups[0], groups[1], 1);
    }
}

/// Behind the title's pass `program` of water or glass ([`LAYERS`]), whose own
/// table begins at the byte offset `word`: this frame's samples go into its
/// targets. `true`: the caller binds the title's compute state again.
pub(crate) fn record_layer(
    list: &ID3D12GraphicsCommandList,
    program: u64,
    word: u32,
    groups: [u32; 3],
    indirect: Option<Indirect<'_>>,
) -> bool {
    let frame = super::raw::opaque_frame();
    let Some(which) = LAYERS.iter().position(|&known| known == program) else { return false };
    if frame == 0 || !super::raw::selected(frame) || !lays() || word % 32 != 0 || groups.contains(&0) || groups[2] != 1 {
        return false;
    }
    if indirect.as_ref().is_some_and(|args| !plain(args)) {
        return false;
    }
    let Some(heap) = identity::get().filter(|heap| heap.plan().fits(word / 32, 12)) else { return false };
    let extent = EXTENT.load(Acquire);
    let render = [(extent >> 32) as u32, extent as u32];
    let views = LAYER_VIEWS.map(|offset| lookup(word, offset));
    let outputs = layer_set(views, render);
    let mask = 1u64 << (which as u32 * 2 + u32::from(outputs.is_some()));
    if LAYER_CONTRACT.fetch_or(mask, Relaxed) & mask == 0 {
        tracing::info!(frame, layer = ["water", "glass"][which], ?render, ?groups, ?views, ?outputs, "Beer raw: layer texture contract");
    }
    let Some(outputs) = outputs else { return false };
    let Ok(enhanced) = list.cast::<ID3D12GraphicsCommandList7>() else { return false };
    let Some(kit) = kit(list) else { return false };
    let Some(layers) = &kit.layers else { return false };
    if frame != super::raw::opaque_frame() || LAYER_VIEWS.map(|offset| lookup(word, offset)) != views {
        return false;
    }
    let constants = [render[0], render[1], outputs, 0];
    uav_fence(&enhanced);
    // SAFETY: as in [`record`].
    unsafe {
        let own = D3D12_GPU_DESCRIPTOR_HANDLE { ptr: heap.gpu_start() + u64::from(word) };
        layer(list, layers, own, constants, kit.latch_at() + (frame % 256) * 16 + 4 * (1 + which as u64));
        run(list, || uav_fence(&enhanced), indirect, render.map(|n| n.div_ceil(8)));
    }
    uav_fence(&enhanced);
    LAID.fetch_add(1, Relaxed);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn packed_views_are_same_size_and_writable_without_aliasing_source() {
        let render = [1706, 960];
        let src = View {
            id: 1,
            format: DXGI_FORMAT_R11G11B10_FLOAT.0,
            width: 1706,
            height: 960,
            uav: false,
        };
        let dst = View {
            id: 2,
            format: DXGI_FORMAT_R32_UINT.0,
            uav: true,
            ..src
        };
        assert!(match_set(src, dst, dst, render));
        assert!(match_set(src, dst, View { id: 3, ..dst }, render));
        assert!(!match_set(src, dst, dst, [0, 0]));
        for bad in [
            View { id: 1, ..dst },
            View { width: 853, ..dst },
            View { height: 480, ..dst },
            View { uav: false, ..dst },
            View {
                format: src.format,
                ..dst
            },
        ] {
            assert!(!match_set(src, bad, dst, render));
            assert!(!match_set(src, dst, bad, render));
        }
    }
    #[test]
    fn a_layer_needs_its_samples_owners_and_one_target() {
        let render = [1706, 960];
        let samples = View { id: 1, format: DXGI_FORMAT_R11G11B10_FLOAT.0, width: 1706, height: 960, uav: false };
        let owners = View { id: 2, format: DXGI_FORMAT_R32_UINT.0, ..samples };
        let target = View { id: 3, uav: true, ..owners };
        let [s, o, t] = [samples, owners, target].map(Some);
        assert_eq!(layer_set([s, o, t, None], render), Some(1));
        assert_eq!(layer_set([s, o, None, t], render), Some(2));
        assert_eq!(layer_set([s, o, t, t], render), Some(3));
        assert_eq!(layer_set([Some(View { format: DXGI_FORMAT_R16G16B16A16_FLOAT.0, ..samples }), o, t, None], render), Some(1));
        assert_eq!(layer_set([s, o, None, None], render), None);
        assert_eq!(layer_set([None, o, t, t], render), None);
        assert_eq!(layer_set([s, None, t, t], render), None);
        assert_eq!(layer_set([Some(View { width: 853, ..samples }), o, t, t], render), None, "half the size");
        assert_eq!(layer_set([s, o, Some(View { id: 2, ..target }), None], render), None, "read and written");
    }

    const UAV: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_UNORDERED_ACCESS;
    const READ: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE;

    /// A visible heap whose entries are made one by one.
    struct Heap {
        heap: ID3D12DescriptorHeap,
        step: u32,
    }

    impl Heap {
        fn new(device: &ID3D12Device) -> Heap {
            let desc = D3D12_DESCRIPTOR_HEAP_DESC {
                Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                NumDescriptors: 256,
                Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                NodeMask: 0,
            };
            // SAFETY: a complete description on a live device.
            unsafe {
                Heap { heap: device.CreateDescriptorHeap(&desc).unwrap(), step: device.GetDescriptorHandleIncrementSize(desc.Type) }
            }
        }
        fn at(&self, index: u32) -> D3D12_CPU_DESCRIPTOR_HANDLE {
            // SAFETY: a live heap.
            D3D12_CPU_DESCRIPTOR_HANDLE { ptr: unsafe { self.heap.GetCPUDescriptorHandleForHeapStart() }.ptr + (index * self.step) as usize }
        }
        fn table(&self, index: u32) -> D3D12_GPU_DESCRIPTOR_HANDLE {
            // SAFETY: a live heap.
            D3D12_GPU_DESCRIPTOR_HANDLE { ptr: unsafe { self.heap.GetGPUDescriptorHandleForHeapStart() }.ptr + u64::from(index * self.step) }
        }
    }

    fn unpacked(bytes: [u8; 4]) -> f32 {
        let word = u32::from_le_bytes(bytes);
        (word & 511) as f32 * 2f32.powi((word >> 27) as i32 - 24)
    }

    /// The title's own numbers of the tests: as if its result were 7 everywhere.
    fn title_result() -> [u8; 4] {
        (7u32 | 7 << 9 | 7 << 18 | 24 << 27).to_le_bytes()
    }

    #[test]
    fn a_spark_is_weighed_down_and_an_untraced_pixel_keeps_the_title_s() {
        use crate::streamline::card_tests::Bench;
        const N: u32 = 64;
        let bench = Bench::software();
        let device = &bench.device;
        let kit = Kit::create(device).unwrap();
        let heap = Heap::new(device);
        let none = D3D12_RESOURCE_FLAG_NONE;
        let samples = bench.texture([N; 2], DXGI_FORMAT_R16G16B16A16_FLOAT, none, READ);
        let (spark, untraced) = ((20u32, 20u32), (40u32, 40u32));
        // 0x3C00 is 1, 0x63D0 is 1000.
        bench.fill(&samples, READ, |x, y| {
            let v: u16 = if (x, y) == spark { 0x63D0 } else { 0x3C00 };
            let mut bytes = [0u8; 8];
            bytes.chunks_mut(2).for_each(|c| c.copy_from_slice(&v.to_le_bytes()));
            bytes
        });
        // One normal and one roughness.
        let material = bench.texture([N; 2], DXGI_FORMAT_R8G8B8A8_UNORM, none, READ);
        bench.fill(&material, READ, |_, _| [128, 200, 90, 20]);
        let exposure = bench.texture([1; 2], DXGI_FORMAT_R32_FLOAT, none, READ);
        bench.fill(&exposure, READ, |_, _| 1f32.to_le_bytes());
        let targets = [(); 2].map(|_| bench.texture([N; 2], DXGI_FORMAT_R32_UINT, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, UAV));
        let scales = bench.storage(&[1f32.to_bits(); 4]);
        let mut frame = [0u32; 128];
        (frame[0x190 / 4], frame[0x90 / 4], frame[0x74 / 4]) = (1f32.to_bits(), 1f32.to_bits(), 24f32.to_bits());
        let frame = bench.storage(&frame);
        let mut rays = vec![5f32.to_bits(); 4 + (N * N) as usize];
        rays[..4].copy_from_slice(&[N, N, 1, 77]);
        rays[4 + (untraced.1 * N + untraced.0) as usize] = 0;
        let rays = bench.storage(&rays);
        let latch = bench.storage(&[0; 4]);
        const SHARED: u32 = 32;
        // SAFETY: live resources and entries inside the heap.
        unsafe {
            device.CreateShaderResourceView(&samples, None, heap.at(6));
            device.CreateShaderResourceView(&material, None, heap.at(12));
            device.CreateUnorderedAccessView(&targets[0], None, None, heap.at(15));
            device.CreateUnorderedAccessView(&targets[1], None, None, heap.at(17));
            device.CreateShaderResourceView(&exposure, None, heap.at(SHARED + EXPOSURE_ENTRY));
            let raw = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: DXGI_FORMAT_R32_TYPELESS,
                ViewDimension: D3D12_SRV_DIMENSION_BUFFER,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                    Buffer: D3D12_BUFFER_SRV { NumElements: 4, Flags: D3D12_BUFFER_SRV_FLAG_RAW, ..Default::default() },
                },
            };
            device.CreateShaderResourceView(&scales, Some(&raw), heap.at(SHARED + SCALES_ENTRY));
            let constants = D3D12_CONSTANT_BUFFER_VIEW_DESC { BufferLocation: frame.GetGPUVirtualAddress(), SizeInBytes: 512 };
            device.CreateConstantBufferView(Some(&constants), heap.at(SHARED + FRAME_ENTRY));
        }
        let run_with = |number: u32| {
            for target in &targets {
                bench.fill(target, UAV, |_, _| title_result());
            }
            // SAFETY: all of it lives until the bench has waited.
            bench.run(|list| unsafe {
                list.SetDescriptorHeaps(&[Some(heap.heap.clone())]);
                let constants = [N, N, 1, 0, number, WEIGH | HAS_RAYS, 0, 0];
                kit.solid(list, [heap.table(0), heap.table(SHARED)], constants, latch.GetGPUVirtualAddress(), rays.GetGPUVirtualAddress());
                run(list, || (), None, [N.div_ceil(16); 2]);
            });
            targets.each_ref().map(|t| bench.texels::<4>(t, UAV))
        };
        let [first, second] = run_with(77);
        assert_eq!(first, second, "both of the title's targets");
        let at = |(x, y): (u32, u32)| (y * N + x) as usize;
        let far = unpacked(first[at((4, 50))]);
        assert!((far - 1.0).abs() < 0.02, "where all is alike nothing changes: {far}");
        let bright = unpacked(first[at(spark)]);
        assert!(bright > 1.0 && bright < 100.0, "a spark of 1000 comes down to {bright}");
        assert_eq!(first[at(untraced)], title_result(), "no ray: the title's stays");
        // The rays of another frame say nothing: light alone tells then.
        let [first, _] = run_with(78);
        assert!((unpacked(first[at(untraced)]) - 1.0).abs() < 0.02);
    }

    #[test]
    fn water_and_glass_get_their_samples_where_they_are() {
        use crate::streamline::card_tests::Bench;
        const N: u32 = 16;
        let bench = Bench::software();
        let device = &bench.device;
        let kit = Kit::create(device).unwrap();
        let heap = Heap::new(device);
        let samples = bench.texture([N; 2], DXGI_FORMAT_R16G16B16A16_FLOAT, D3D12_RESOURCE_FLAG_NONE, READ);
        bench.fill(&samples, READ, |_, _| [0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40]);
        let owners = bench.texture([N; 2], DXGI_FORMAT_R32_UINT, D3D12_RESOURCE_FLAG_NONE, READ);
        bench.fill(&owners, READ, |x, _| if x < 8 { 5u32 } else { u32::MAX }.to_le_bytes());
        let target = bench.texture([N; 2], DXGI_FORMAT_R32_UINT, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS, UAV);
        bench.fill(&target, UAV, |_, _| title_result());
        let latch = bench.storage(&[0; 4]);
        let [s, o, _, second] = LAYER_VIEWS;
        // SAFETY: live resources and entries inside the heap; all of it lives until the bench has waited.
        unsafe {
            device.CreateShaderResourceView(&samples, None, heap.at(s));
            device.CreateShaderResourceView(&owners, None, heap.at(o));
            device.CreateUnorderedAccessView(&target, None, None, heap.at(second));
            bench.run(|list| {
                list.SetDescriptorHeaps(&[Some(heap.heap.clone())]);
                layer(list, kit.layers.as_ref().unwrap(), heap.table(0), [N, N, 2, 0], latch.GetGPUVirtualAddress());
                run(list, || (), None, [N.div_ceil(8); 2]);
            });
        }
        let seen = bench.texels::<4>(&target, UAV);
        assert!((unpacked(seen[3]) - 2.0).abs() < 0.02);
        assert_eq!(seen[12], title_result(), "nobody's: the title's stays");
    }
}
