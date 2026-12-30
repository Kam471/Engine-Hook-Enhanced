//! Opaque raw sample handoff for the direct or GPU-predicated full-grid resolve.
//! The original title dispatch runs first. A missing contract leaves it intact.
//! Use the already bound heap and its still-live views. Never follow a recorded
//! resource address. Glass and water retain their stock passes.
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
    latch: ID3D12Resource,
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
    fn create(device: &ID3D12Device) -> Result<Kit> {
        let code = include_bytes!(concat!(env!("OUT_DIR"), "/energy.dxil"));
        let range = |kind, register, offset| D3D12_DESCRIPTOR_RANGE {
            RangeType: kind,
            NumDescriptors: 1,
            BaseShaderRegister: register,
            OffsetInDescriptorsFromTableStart: offset,
            ..Default::default()
        };
        let ranges = [
            range(D3D12_DESCRIPTOR_RANGE_TYPE_SRV, 0, 6),
            range(D3D12_DESCRIPTOR_RANGE_TYPE_UAV, 0, 15),
            range(D3D12_DESCRIPTOR_RANGE_TYPE_UAV, 1, 17),
        ];
        let parameters = [
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                        NumDescriptorRanges: 3,
                        pDescriptorRanges: ranges.as_ptr(),
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Constants: D3D12_ROOT_CONSTANTS {
                        ShaderRegister: 0,
                        RegisterSpace: 0,
                        Num32BitValues: 4,
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_UAV,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Descriptor: D3D12_ROOT_DESCRIPTOR {
                        ShaderRegister: 2,
                        RegisterSpace: 0,
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
        ];
        let desc = D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: 3,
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
        let bytes = unsafe {
            std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize())
        };
        // SAFETY: a live device and a serialized signature.
        let root: ID3D12RootSignature = hr(Step::Pipeline, unsafe {
            device.CreateRootSignature(0, bytes)
        })?;
        let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
            // SAFETY: a borrow the description never releases.
            pRootSignature: std::mem::ManuallyDrop::new(Some(unsafe {
                ID3D12RootSignature::from_raw(root.as_raw())
            })),
            CS: D3D12_SHADER_BYTECODE {
                pShaderBytecode: code.as_ptr().cast(),
                BytecodeLength: code.len(),
            },
            ..Default::default()
        };
        // SAFETY: a complete description.
        let pipeline: ID3D12PipelineState = hr(Step::Pipeline, unsafe {
            device.CreateComputePipelineState(&desc)
        })?;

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
        && [input, first, second].iter().all(|v| {
            v.id != 0
                && v.width >= render[0]
                && v.height >= render[1]
                && v.width - render[0] < 64
                && v.height - render[1] < 64
        })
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
        && !PLAIN
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(&(args.signature.as_raw() as usize))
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
    let Some(kit) = KIT.get_or_init(|| {
        let mut device: Option<ID3D12Device> = None;
        // SAFETY: GetDevice gives us a new reference to the active device.
        unsafe { list.GetDevice(&mut device) }.ok()?;
        Kit::create(&device?)
            .map_err(|e| tracing::warn!(?e, "Beer raw: energy PSO unavailable"))
            .ok()
    }) else {
        return false;
    };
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
    let constants = [render[0], render[1], u32::from(f.id != s.id), 0u32];
    uav_fence(&enhanced);
    // SAFETY: the verified descriptors in the console list's visible heap
    // have the expected view types, bounds and formats. Keep the same heap.
    unsafe {
        list.SetComputeRootSignature(&kit.root);
        list.SetPipelineState(&kit.pipeline);
        list.SetComputeRootDescriptorTable(
            0,
            D3D12_GPU_DESCRIPTOR_HANDLE {
                ptr: heap.gpu_start() + u64::from(word),
            },
        );
        list.SetComputeRootUnorderedAccessView(
            2,
            kit.latch.GetGPUVirtualAddress() + (frame % 256) * 16,
        );
        list.SetComputeRoot32BitConstants(1, 4, constants.as_ptr().cast(), 0);
        if let Some(arg) = indirect {
            // First clear, then let the same GPU-side indirect work set a
            // per-frame marker. Never read unmapped samples on zero groups.
            list.SetComputeRoot32BitConstant(1, 1, 3);
            list.Dispatch(1, 1, 1);
            uav_fence(&enhanced);
            list.SetComputeRoot32BitConstant(1, 2, 3);
            list.ExecuteIndirect(
                arg.signature,
                1,
                arg.arguments,
                arg.offset,
                arg.count,
                arg.count_offset,
            );
            uav_fence(&enhanced);
            list.SetComputeRoot32BitConstant(1, 3, 3);
        }
        list.Dispatch(render[0].div_ceil(8), render[1].div_ceil(8), 1);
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
}
