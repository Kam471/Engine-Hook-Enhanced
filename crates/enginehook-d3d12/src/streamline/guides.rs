//! DX12 material guides for Ray Reconstruction. Only a draw using the
//! complete six-target opaque pass can arm a capture. Descriptor records
//! contain identities, never borrowed pointers to dereference later. Copy
//! from a live barrier's resource while its RT layout is known, before the
//! title can alias that storage, then restore the title's original layout.
//! A missing draw, transition, camera, or size match leaves DLSS SR in charge.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

use super::dlss::Request;
use crate::error::{Error, Result, Step, hr};
use crate::present::transition;
use crate::texture::layout;

const SETS: usize = 4;
const REST: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATES(
    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE.0 | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE.0,
);

#[derive(Clone, Copy)]
struct Target {
    identity: usize,
    format: DXGI_FORMAT,
    size: [u32; 2],
    stride: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Pass {
    frame: u64,
    size: [u32; 2],
    material: [usize; 3],
}

static VIEWS: LazyLock<Mutex<HashMap<usize, Target>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
/// The size the last upscale asked for (width and height, 0 before the first): a smaller pass is a
/// mirror's or a screen's, and must not take the scene's place.
static SCENE: AtomicU64 = AtomicU64::new(0);

fn packed(size: [u32; 2]) -> u64 {
    (u64::from(size[0]) << 32) | u64::from(size[1])
}
/// Whether a pass of `size` can hold a scene of the packed size `scene`.
fn covers(size: [u32; 2], scene: u64) -> bool {
    size[0] >= (scene >> 32) as u32 && size[1] >= scene as u32
}

static MATCHES: AtomicU64 = AtomicU64::new(0);
static WRONG_FRAME: AtomicU64 = AtomicU64::new(0);
static SIX: AtomicU64 = AtomicU64::new(0);
static DRAWS: AtomicU64 = AtomicU64::new(0);
static MISSES: AtomicU64 = AtomicU64::new(0);
static SUCCESSES: AtomicU64 = AtomicU64::new(0);
static LATE: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static PENDING: Cell<Option<(usize, Pass)>> = const { Cell::new(None) };
}

fn held<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

fn refuse(shape: &'static str) -> Error {
    Error::Unsupported {
        step: Step::Pipeline,
        shape,
    }
}

fn shape(d: &D3D12_RESOURCE_DESC) -> bool {
    d.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
        && d.DepthOrArraySize == 1
        && d.MipLevels == 1
        && d.SampleDesc.Count == 1
        && d.Width >= 320
        && d.Height >= 180
        && d.Width <= 16384
        && d.Height <= 16384
}

/// Keep the native handle mapping even for targets made before SL starts.
pub(crate) fn note_rtv(
    device: &ID3D12Device,
    handle: usize,
    resource: Option<&ID3D12Resource>,
    view: &D3D12_RENDER_TARGET_VIEW_DESC,
) {
    let mut views = held(&VIEWS);
    views.remove(&handle);
    let Some(r) = resource else { return };
    if view.ViewDimension != D3D12_RTV_DIMENSION_TEXTURE2D {
        return;
    }
    // SAFETY: both are live at CreateRenderTargetView.
    let d = unsafe { r.GetDesc() };
    if !shape(&d) {
        return;
    }
    // SAFETY: same live device.
    let stride =
        unsafe { device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV) } as usize;
    views.insert(
        handle,
        Target {
            identity: r.as_raw() as usize,
            format: view.Format,
            size: [d.Width as u32, d.Height],
            stride,
        },
    );
}

fn signature(formats: [DXGI_FORMAT; 6]) -> bool {
    let rgba = DXGI_FORMAT_R8G8B8A8_UNORM;
    formats
        == [
            DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
            rgba,
            rgba,
            rgba,
            DXGI_FORMAT_R16G16_FLOAT,
            rgba,
        ]
}

pub(crate) fn bind(
    list: usize,
    handles: &[D3D12_CPU_DESCRIPTOR_HANDLE],
    single: bool,
    depth: bool,
) {
    if !super::rr_ready() {
        return;
    }
    PENDING.set(None);
    if handles.len() != 6 || !depth {
        return;
    }
    let count = SIX.fetch_add(1, Relaxed);
    let views = held(&VIEWS);
    let Some(&first) = views.get(&handles[0].ptr) else {
        return;
    };
    let mut targets = [first; 6];
    for i in 1..6 {
        let ptr = if single {
            handles[0].ptr + i * first.stride
        } else {
            handles[i].ptr
        };
        let Some(&target) = views.get(&ptr) else {
            return;
        };
        if target.size != first.size {
            return;
        }
        targets[i] = target;
    }
    let formats = targets.map(|t| t.format);
    if count < 3 {
        tracing::info!(?formats, size = ?first.size, "RR guides: six-target pass");
    }
    if signature(formats) && covers(first.size, SCENE.load(Relaxed)) {
        MATCHES.fetch_add(1, Relaxed);
        let material = [
            targets[0].identity,
            targets[1].identity,
            targets[2].identity,
        ];
        let pass = Pass {
            frame: super::numbers::being_drawn(),
            size: first.size,
            material,
        };
        // A parallel recording thread can observe the target transitions
        // before the first draw returns. Start gathering on the exact bind,
        // but only publish a set that also has a draw in this very frame.
        if pass.frame != 0 {
            let mut state = held(&FRAME);
            if state.pass != Some(pass) {
                state.pass = Some(pass);
                state.drawn = false;
                state.mask = 0;
            }
        }
        PENDING.set(Some((list, pass)));
    }
}

#[inline]
pub(crate) fn drawn(list: usize) {
    if !super::rr_ready() {
        return;
    }
    if let Some((owner, pass)) = PENDING.get() {
        if owner != list {
            return;
        }
        PENDING.set(None);
        if pass.frame == 0 || pass.frame != super::numbers::being_drawn() {
            WRONG_FRAME.fetch_add(1, Relaxed);
            return;
        }
        DRAWS.fetch_add(1, Relaxed);
        let mut frame = held(&FRAME);
        frame.drawn = true;
        if frame.pass != Some(pass) {
            frame.pass = Some(pass);
            frame.mask = 0;
        }
    }
}

#[derive(Clone)]
pub(super) struct Decoded {
    pub(super) albedo: ID3D12Resource,
    pub(super) specular: ID3D12Resource,
    pub(super) normal_roughness: ID3D12Resource,
    /// How far mirrored light went; `None` in a frame without it.
    pub(super) distance: Option<ID3D12Resource>,
}

/// Views a set has in the heap: three materials and the depth, then four outputs.
const READS: usize = 4;
const SLOTS: usize = READS + 4;
/// Bits of the shader's flags.
const HAS_DISTANCE: u32 = 1;
const HAS_DEPTH: u32 = 2;
const DEPTH_INVERTED: u32 = 4;

struct Set {
    size: [u32; 2],
    snapshot: [ID3D12Resource; 3],
    decoded: Decoded,
    distance: ID3D12Resource,
}

struct Kit {
    device: ID3D12Device,
    root: ID3D12RootSignature,
    pipeline: ID3D12PipelineState,
    heap: ID3D12DescriptorHeap,
    step: u32,
    sets: [Option<Set>; SETS],
    old: Vec<(u64, Set)>,
    frame: u64,
    sequence: u64,
}

// SAFETY: D3D12 COM objects are free-threaded. The mutex serializes recording.
unsafe impl Send for Kit {}

struct Frame {
    pass: Option<Pass>,
    prior_binding: Option<Pass>,
    /// The frame decoded last, and which of its copies are recorded: the title records on several
    /// threads, and one can come to the end of its opaque pass after the upscale was recorded.
    late: Option<(Pass, u8)>,
    /// The last frame all three copies were recorded for, in time or late.
    whole: u64,
    mask: u8,
    drawn: bool,
    kit: Option<Kit>,
}

static FRAME: Mutex<Frame> = Mutex::new(Frame {
    pass: None,
    prior_binding: None,
    late: None,
    whole: 0,
    mask: 0,
    drawn: false,
    kit: None,
});

impl Kit {
    fn create(device: &ID3D12Device) -> Result<Kit> {
        let code = include_bytes!(concat!(env!("OUT_DIR"), "/guides.dxil"));
        let range = |kind, count| D3D12_DESCRIPTOR_RANGE {
            RangeType: kind,
            NumDescriptors: count,
            OffsetInDescriptorsFromTableStart: D3D12_DESCRIPTOR_RANGE_OFFSET_APPEND,
            ..Default::default()
        };
        let ranges = [
            range(D3D12_DESCRIPTOR_RANGE_TYPE_SRV, READS as u32),
            range(D3D12_DESCRIPTOR_RANGE_TYPE_UAV, (SLOTS - READS) as u32),
        ];
        let parameters = [
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                        NumDescriptorRanges: 2,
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
                        Num32BitValues: 20,
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_UAV,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    Descriptor: D3D12_ROOT_DESCRIPTOR { ShaderRegister: 4, RegisterSpace: 0 },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
        ];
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
        let blob = blob.ok_or(refuse("rr-guide-root"))?;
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
        let desc = D3D12_DESCRIPTOR_HEAP_DESC {
            Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
            NumDescriptors: (SLOTS * SETS) as u32,
            Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
            NodeMask: 0,
        };
        // SAFETY: a complete description.
        let heap: ID3D12DescriptorHeap = hr(Step::DescriptorHeap, unsafe {
            device.CreateDescriptorHeap(&desc)
        })?;
        // SAFETY: a live device.
        let step = unsafe {
            device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
        };
        Ok(Kit {
            device: device.clone(),
            root,
            pipeline,
            heap,
            step,
            sets: [const { None }; SETS],
            old: Vec::new(),
            frame: 0,
            sequence: 0,
        })
    }

    fn texture(&self, size: [u32; 2], format: DXGI_FORMAT) -> Result<ID3D12Resource> {
        let input = format == DXGI_FORMAT_R8G8B8A8_TYPELESS;
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
            Width: size[0].into(),
            Height: size[1],
            DepthOrArraySize: 1,
            MipLevels: 1,
            Format: format,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Flags: if input {
                D3D12_RESOURCE_FLAG_NONE
            } else {
                D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS
            },
            ..Default::default()
        };
        let heap = D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_DEFAULT,
            ..Default::default()
        };
        let mut made: Option<ID3D12Resource> = None;
        // SAFETY: complete descriptions and an out slot.
        hr(Step::CommittedResource, unsafe {
            self.device.CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &desc,
                if input {
                    D3D12_RESOURCE_STATE_COPY_DEST
                } else {
                    REST
                },
                None,
                &mut made,
            )
        })?;
        made.ok_or(refuse("rr-guide-texture"))
    }

    fn begin(&mut self, pass: Pass) -> Result<&Set> {
        // Simulation frame IDs may skip. Advance by recorded frames so
        // a skipped simulation cannot immediately reuse a live descriptor.
        if self.frame != pass.frame {
            self.sequence += 1;
            self.frame = pass.frame;
        }
        let at = (self.sequence % SETS as u64) as usize;
        self.old
            .retain(|(since, _)| self.sequence < since + 4 * SETS as u64);
        if self.sets[at].as_ref().is_none_or(|s| s.size != pass.size) {
            let input = || self.texture(pass.size, DXGI_FORMAT_R8G8B8A8_TYPELESS);
            let output = || self.texture(pass.size, DXGI_FORMAT_R16G16B16A16_FLOAT);
            // One group of decoded pictures for all sets: each is written and read in the same
            // list, and the lists run one behind the other. (Four of them were 170 MiB at
            // 1706x960, which a card of 10 GB does not have to spare.)
            let made = self.sets.iter().flatten().find(|s| s.size == pass.size).map(|s| (s.decoded.clone(), s.distance.clone()));
            let (decoded, distance) = match made {
                Some(made) => made,
                None => (
                    Decoded { albedo: output()?, specular: output()?, normal_roughness: output()?, distance: None },
                    self.texture(pass.size, DXGI_FORMAT_R16_FLOAT)?,
                ),
            };
            let set = Set { size: pass.size, snapshot: [input()?, input()?, input()?], decoded, distance };
            if let Some(old) = self.sets[at].replace(set) {
                self.old.push((self.sequence, old));
            }
        }
        self.sets[at].as_ref().ok_or(refuse("rr-guide-set"))
    }

    fn dispatch(
        &self,
        list: &ID3D12GraphicsCommandList,
        pass: Pass,
        constants: [u32; 20],
        depth: Option<(&ID3D12Resource, DXGI_FORMAT)>,
        distance: Option<u64>,
    ) -> Option<Decoded> {
        if self.frame != pass.frame {
            return None;
        }
        let at = (self.sequence % SETS as u64) as usize;
        let set = self.sets[at].as_ref()?;
        let first = (at * SLOTS) as u32 * self.step;
        let out = &set.decoded;
        let outputs = [&out.albedo, &out.specular, &out.normal_roughness, &set.distance];
        // SAFETY: one group of descriptors per in-flight set. Inputs
        // rest in COPY_DEST. The private outputs rest in the SL SRV state.
        // The enclosing upscale call rebinds the title's compute state.
        unsafe {
            let cpu = self.heap.GetCPUDescriptorHandleForHeapStart().ptr + first as usize;
            let slot = |i: usize| D3D12_CPU_DESCRIPTOR_HANDLE {
                ptr: cpu + i * self.step as usize,
            };
            for (i, texture) in set.snapshot.iter().enumerate() {
                let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                    Format: if i == 0 {
                        DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
                    } else {
                        DXGI_FORMAT_R8G8B8A8_UNORM
                    },
                    ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                    Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                    Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                        Texture2D: D3D12_TEX2D_SRV {
                            MipLevels: 1,
                            ..Default::default()
                        },
                    },
                };
                self.device
                    .CreateShaderResourceView(texture, Some(&desc), slot(i));
            }
            // (A null view where the depth cannot be read: the shader is told.)
            let desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
                Format: depth.map_or(DXGI_FORMAT_R32_FLOAT, |(_, format)| format),
                ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
                Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
                Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() } },
            };
            self.device.CreateShaderResourceView(depth.map(|(texture, _)| texture), Some(&desc), slot(3));
            for (i, texture) in outputs.into_iter().enumerate() {
                self.device.CreateUnorderedAccessView(texture, None, None, slot(READS + i));
            }
            let input = |before, after| {
                set.snapshot
                    .each_ref()
                    .map(|t| transition(t, before, after))
            };
            let output = |before, after| outputs.map(|t| transition(t, before, after));
            list.ResourceBarrier(&input(
                D3D12_RESOURCE_STATE_COPY_DEST,
                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
            ));
            list.ResourceBarrier(&output(REST, D3D12_RESOURCE_STATE_UNORDERED_ACCESS));
            list.SetDescriptorHeaps(&[Some(self.heap.clone())]);
            list.SetComputeRootSignature(&self.root);
            list.SetPipelineState(&self.pipeline);
            list.SetComputeRootDescriptorTable(
                0,
                D3D12_GPU_DESCRIPTOR_HANDLE {
                    ptr: self.heap.GetGPUDescriptorHandleForHeapStart().ptr + u64::from(first),
                },
            );
            list.SetComputeRoot32BitConstants(1, constants.len() as u32, constants.as_ptr().cast(), 0);
            // (Not read without its flag.)
            list.SetComputeRootUnorderedAccessView(2, distance.unwrap_or_default());
            list.Dispatch(constants[0].div_ceil(8), constants[1].div_ceil(8), 1);
            list.ResourceBarrier(&output(D3D12_RESOURCE_STATE_UNORDERED_ACCESS, REST));
            list.ResourceBarrier(&input(
                D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                D3D12_RESOURCE_STATE_COPY_DEST,
            ));
        }
        Some(Decoded { distance: distance.map(|_| set.distance.clone()), ..out.clone() })
    }
}

fn copy(list: &ID3D12GraphicsCommandList7, source: &ID3D12Resource, dest: &ID3D12Resource) {
    let rt = D3D12_BARRIER_LAYOUT_RENDER_TARGET;
    let src = D3D12_BARRIER_LAYOUT_COPY_SOURCE;
    let barrier =
        |a, b| layout::barrier(source, a, b, layout::ALL, D3D12_TEXTURE_BARRIER_FLAG_NONE);
    layout::record(
        list,
        &[D3D12_TEXTURE_BARRIER {
            SyncBefore: D3D12_BARRIER_SYNC_RENDER_TARGET,
            SyncAfter: D3D12_BARRIER_SYNC_COPY,
            AccessBefore: D3D12_BARRIER_ACCESS_RENDER_TARGET,
            AccessAfter: D3D12_BARRIER_ACCESS_COPY_SOURCE,
            ..barrier(rt, src)
        }],
    );
    // SAFETY: live single-mip RGBA8 textures with identical extents and
    // compatible formats. Only the snapshot ever enters COPY_DEST.
    unsafe { list.CopyResource(dest, source) };
    layout::record(
        list,
        &[D3D12_TEXTURE_BARRIER {
            SyncBefore: D3D12_BARRIER_SYNC_COPY,
            SyncAfter: D3D12_BARRIER_SYNC_RENDER_TARGET,
            AccessBefore: D3D12_BARRIER_ACCESS_COPY_SOURCE,
            AccessAfter: D3D12_BARRIER_ACCESS_RENDER_TARGET,
            ..barrier(src, rt)
        }],
    );
}

fn snapshot(
    kit: &mut Option<Kit>,
    list: &ID3D12GraphicsCommandList7,
    pass: Pass,
    index: usize,
    source: &ID3D12Resource,
) -> Result<()> {
    if kit.is_none() {
        let mut device: Option<ID3D12Device> = None;
        // SAFETY: the source is borrowed from a checked live barrier.
        hr(Step::Pipeline, unsafe { source.GetDevice(&mut device) })?;
        *kit = Some(Kit::create(&device.ok_or(refuse("rr-guide-device"))?)?);
    }
    let set = kit.as_mut().ok_or(refuse("rr-guide-kit"))?.begin(pass)?;
    copy(list, source, &set.snapshot[index]);
    Ok(())
}

pub(crate) fn capture(list: &ID3D12GraphicsCommandList7, barriers: &[D3D12_TEXTURE_BARRIER]) {
    if !super::rr_ready() {
        return;
    }
    for (i, b) in barriers.iter().enumerate() {
        if b.LayoutBefore != D3D12_BARRIER_LAYOUT_RENDER_TARGET
            || b.LayoutAfter == b.LayoutBefore
            || b.SyncBefore.0 & D3D12_BARRIER_SYNC_SPLIT.0 != 0
            || b.SyncAfter.0 & D3D12_BARRIER_SYNC_SPLIT.0 != 0
            || b.Flags != D3D12_TEXTURE_BARRIER_FLAG_NONE
        {
            continue;
        }
        let Some(source) = b.pResource.as_ref() else {
            continue;
        };
        let mut frame = held(&FRAME);
        let now = super::numbers::being_drawn();
        if now == 0 {
            capture_late(&mut frame, list, barriers, i, source);
            continue;
        }
        // A worker may record the end transition before the worker that
        // records this frame's first opaque draw. A preceding identity match
        // can ONLY start a new snapshot, never authorise consumption. The
        // GPU copy is from this live barrier on the current frame. A fresh
        // six-target bind plus matching draw are still mandatory in decode.
        let Some(pass) = frame.pass.filter(|pass| pass.frame == now).or_else(|| {
            let prior = frame.prior_binding?;
            if !follows(prior.frame, now) {
                return None;
            }
            Some(Pass {
                frame: now,
                ..prior
            })
        }) else {
            continue;
        };
        let Some(index) = pass
            .material
            .iter()
            .position(|id| *id == source.as_raw() as usize)
        else {
            continue;
        };
        if barriers[..i]
            .iter()
            .any(|prev| prev.pResource.as_ref() == Some(source))
        {
            continue;
        }
        // (The live resource comes from this very barrier, never
        // reconstructed from an old descriptor's numeric identity.)
        if !material(source, pass.size) {
            continue;
        }
        if frame.pass != Some(pass) {
            frame.pass = Some(pass);
            frame.mask = 0;
            frame.drawn = false;
        }
        match snapshot(&mut frame.kit, list, pass, index, source) {
            Ok(()) => {
                frame.mask |= 1 << index;
                if frame.mask == 7 {
                    frame.whole = pass.frame;
                }
            }
            Err(why) => {
                frame.mask = 0;
                frame.pass = None;
                enginehook_telemetry::once! {
                    tracing::warn!(%why, "RR guides: snapshot unavailable, falling back to SR");
                }
                return;
            }
        }
    }
}

/// A material of the frame decoded last whose thread came to it after the upscale was recorded.
/// Its copy still runs before the decoding does: only what the frame lacks, each once, and only
/// while the sets are at that frame.
fn capture_late(frame: &mut Frame, list: &ID3D12GraphicsCommandList7, barriers: &[D3D12_TEXTURE_BARRIER], at: usize, source: &ID3D12Resource) {
    let Some((pass, mask)) = frame.late else { return };
    let Some(index) = pass.material.iter().position(|id| *id == source.as_raw() as usize) else { return };
    if mask & 1 << index != 0
        || frame.kit.as_ref().is_some_and(|kit| kit.frame > pass.frame)
        || barriers[..at].iter().any(|prev| prev.pResource.as_ref() == Some(source))
        || !material(source, pass.size)
        || snapshot(&mut frame.kit, list, pass, index, source).is_err()
    {
        return;
    }
    let mask = mask | 1 << index;
    frame.late = Some((pass, mask));
    if mask == 7 {
        frame.whole = frame.whole.max(pass.frame);
    }
}

/// Whether `source` is a material target of a pass of `size`.
fn material(source: &ID3D12Resource, size: [u32; 2]) -> bool {
    // SAFETY: the live resource of a barrier that is being recorded.
    let d = unsafe { source.GetDesc() };
    shape(&d)
        && [d.Width as u32, d.Height] == size
        && matches!(d.Format, DXGI_FORMAT_R8G8B8A8_TYPELESS | DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB)
}

fn take_drawn(frame: &mut Frame) -> Option<Pass> {
    let confirmed = std::mem::take(&mut frame.drawn);
    frame.pass.take().filter(|_| confirmed)
}
fn usable(p: Pass, number: u64, mask: u8, render: [u32; 2]) -> bool {
    number != 0
        && p.frame == number
        && mask == 7
        && render
            .iter()
            .zip(p.size)
            .all(|(&used, size)| used > 0 && used <= size)
}

/// The title's frame numbers may skip. Which targets the materials were in is known for so
/// many frames: it only starts a copy, and the bind and the draw of the frame itself decide.
const REMEMBERED: u64 = 4;
fn follows(prior: u64, now: u64) -> bool {
    now.checked_sub(prior).is_some_and(|gap| (1..=REMEMBERED).contains(&gap))
}

/// The pass to decode for the upscale `number`, and whether all its copies are recorded already.
///
/// With some still to come the frame is decoded all the same, if the last frames were whole: the
/// card runs the title's lists in the frame's order, so a copy recorded late still lies before the
/// decoding. A copy that never comes leaves what the set held a few frames ago, for
/// [`REMEMBERED`] frames at most; then DLSS SR takes over. (Until then one thread that came late
/// sent a frame to SR, and Ray Reconstruction began again from nothing: reflections that pulse.)
fn chosen(pass: Option<Pass>, prior: Option<Pass>, whole: u64, number: u64, mask: u8, render: [u32; 2]) -> Option<(Pass, bool)> {
    if let Some(pass) = pass.filter(|p| usable(*p, number, mask, render)) {
        return Some((pass, true));
    }
    if number == 0 || !follows(whole, number) {
        return None;
    }
    let pass = pass.or_else(|| prior.filter(|p| follows(p.frame, number)).map(|p| Pass { frame: number, ..p }))?;
    usable(pass, number, 7, render).then_some((pass, false))
}

pub(super) fn decode(
    list: &ID3D12GraphicsCommandList,
    number: u64,
    request: &Request,
    view: &super::camera::View,
) -> Option<Decoded> {
    SCENE.store(packed(request.render), Relaxed);
    let mut frame = held(&FRAME);
    let pass = take_drawn(&mut frame);
    // (Also at a cut of the camera: the targets are the same ones. Forgotten there, the frame
    // behind each cut had no guides.)
    if let Some(known) = pass.filter(|p| p.frame == number && p.size == request.render) {
        frame.prior_binding = Some(known);
    }
    let mask = std::mem::take(&mut frame.mask);
    let found = chosen(pass, frame.prior_binding, frame.whole, number, mask, request.render);
    // What this frame still lacks is taken as it comes ([`capture_late`]).
    frame.late = found.map(|(pass, _)| (pass, mask)).or(pass.map(|pass| (pass, mask)));
    let Some((pass, in_time)) = found else {
        let missed = MISSES.fetch_add(1, Relaxed);
        if missed < 3 || missed.is_multiple_of(100) {
            tracing::info!(number, mask, render = ?request.render, source = ?pass.map(|p| (p.frame, p.size)),
                six_targets = SIX.load(Relaxed), matching = MATCHES.load(Relaxed), stale = WRONG_FRAME.load(Relaxed), opaque_draws = DRAWS.load(Relaxed),
                "RR guides: waiting for same-frame albedo, normal and specular captures");
        }
        return None;
    };
    if !in_time {
        let times = LATE.fetch_add(1, Relaxed) + 1;
        if times <= 3 || times.is_multiple_of(1000) {
            tracing::info!(number, mask, whole = frame.whole, times, "RR guides: decoded with copies still to be recorded");
        }
    }
    if !view.known {
        return None;
    }
    let m = view.matrices(view);
    let mut constants = [0u32; 20];
    constants[..2].copy_from_slice(&request.render);
    constants[2] = m.view_to_clip[0][0].recip().to_bits();
    constants[3] = m.view_to_clip[1][1].recip().to_bits();
    constants[4..7].copy_from_slice(&m.right.map(f32::to_bits));
    constants[8..11].copy_from_slice(&m.up.map(f32::to_bits));
    constants[12..15].copy_from_slice(&m.forward.map(f32::to_bits));
    // SAFETY: the caller's open list.
    let distance = unsafe { super::hit::take(list, request.render) }.unwrap_or_else(|why| {
        enginehook_telemetry::once! {
            tracing::warn!(%why, "RR guides: no room for the reflection distances");
        }
        None
    });
    // SAFETY: the request's live depth texture, borrowed for the call.
    let depth = std::mem::ManuallyDrop::new(unsafe { ID3D12Resource::from_raw(request.depth.resource) });
    let readable = request.depth.state & D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE.0 as u32 != 0;
    // SAFETY: as above.
    let format = super::inputs::readable(unsafe { depth.GetDesc() }.Format).filter(|_| readable);
    constants[16] = view.near.to_bits();
    constants[17] = view.far.to_bits();
    constants[18] = if distance.is_some() { HAS_DISTANCE } else { 0 }
        | if format.is_some() { HAS_DEPTH } else { 0 }
        | if request.depth_inverted() { DEPTH_INVERTED } else { 0 };
    // (The frame's set, also when none of its copies is recorded yet.)
    let kit = frame.kit.as_mut()?;
    kit.begin(pass).ok()?;
    let out = kit.dispatch(list, pass, constants, format.map(|format| (&*depth, format)), distance)?;
    if SUCCESSES.fetch_add(1, Relaxed) == 0 {
        tracing::info!(number, source = ?pass.size, render = ?request.render, distances = distance.is_some(), flags = request.flags,
            "RR guides: decoded albedo, specular and packed normals/roughness from opaque pass");
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_a_previous_address_is_never_enough_to_accept_a_snapshot() {
        let pass = Pass {
            frame: 123,
            size: [1706, 960],
            material: [1, 2, 3],
        };
        let mut frame = Frame {
            pass: Some(pass),
            prior_binding: Some(Pass { frame: 122, ..pass }),
            late: None,
            whole: 0,
            mask: 7,
            drawn: false,
            kit: None,
        };
        assert!(take_drawn(&mut frame).is_none());
        frame.pass = Some(pass);
        frame.drawn = true;
        assert!(take_drawn(&mut frame) == Some(pass));
        assert!(take_drawn(&mut frame).is_none());
    }
    #[test]
    fn the_targets_are_known_for_a_few_frames_and_never_before() {
        assert!(follows(10, 11) && follows(10, 14));
        assert!(!follows(10, 10) && !follows(10, 15) && !follows(11, 10));
    }

    #[test]
    fn copies_recorded_late_do_not_stop_a_frame() {
        let size = [1706, 960];
        let pass = |frame| Pass { frame, size, material: [1, 2, 3] };
        // All in time.
        assert!(chosen(Some(pass(20)), None, 0, 20, 7, size) == Some((pass(20), true)));
        // One of three still to come (a player's log: mask 3), the frame before was whole.
        assert!(chosen(Some(pass(20)), Some(pass(20)), 19, 20, 3, size) == Some((pass(20), false)));
        // Nothing of the pass is recorded yet: the targets of the frame before.
        assert!(chosen(None, Some(pass(19)), 19, 20, 0, size) == Some((pass(20), false)));
        // Never without whole frames shortly before, nor for another picture.
        assert!(chosen(Some(pass(20)), Some(pass(20)), 0, 20, 3, size).is_none());
        assert!(chosen(Some(pass(20)), Some(pass(20)), 15, 20, 3, size).is_none());
        assert!(chosen(Some(pass(20)), Some(pass(20)), 19, 20, 3, [2560, 1440]).is_none());
        assert!(chosen(None, None, 19, 20, 0, size).is_none());
        assert!(chosen(None, Some(pass(19)), 19, 0, 0, size).is_none());
    }

    #[test]
    fn a_mirrors_pass_never_replaces_the_scenes() {
        let scene = packed([1706, 960]);
        assert!(covers([1706, 960], 0) && covers([1706, 960], scene) && covers([1920, 1080], scene));
        assert!(!covers([853, 480], scene) && !covers([1920, 900], scene));
    }
    #[test]
    fn opaque_material_signature_excludes_decals() {
        let mut slots = [DXGI_FORMAT_R8G8B8A8_UNORM; 6];
        slots[0] = DXGI_FORMAT_R8G8B8A8_UNORM_SRGB;
        assert!(!signature(slots));
        slots[4] = DXGI_FORMAT_R16G16_FLOAT;
        assert!(signature(slots));
        slots.swap(1, 4);
        assert!(!signature(slots));
    }

    #[test]
    fn only_complete_fresh_material_guides_covering_the_scene() {
        let p = Pass {
            frame: 21,
            size: [1920, 1080],
            material: [1, 2, 3],
        };
        assert!(usable(p, 21, 7, [1707, 960]));
        for mask in 0..7 {
            assert!(!usable(p, 21, mask, p.size));
        }
        assert!(!usable(p, 22, 7, p.size));
        assert!(!usable(p, 21, 7, [1921, 1080]));
        assert!(!usable(p, 21, 7, [1920, 1081]));
        assert!(!usable(p, 21, 7, [0, 1080]));
    }
}

/// Real GPU fixture for validating DLSSD in isolation from game draw discovery.
#[cfg(test)]
pub(super) fn fixture(
    list: &ID3D12GraphicsCommandList,
    number: u64,
    size: [u32; 2],
    textures: &[ID3D12Resource; 3],
) {
    let mut frame = held(&FRAME);
    let pass = Pass {
        frame: number,
        size,
        material: textures.each_ref().map(|tex| tex.as_raw() as usize),
    };
    let native = list.cast().expect("list7");
    for (i, tex) in textures.iter().enumerate() {
        snapshot(&mut frame.kit, &native, pass, i, tex).expect("snapshot material");
    }
    frame.drawn = true;
    frame.pass = Some(pass);
    frame.mask = 7;

    /// With raw reflections a pixel tells its own ray's distance, one without takes the
    /// nearest of the same surface, and the title's averages are not made.
    #[test]
    fn raw_distances_are_each_pixel_s_own() {
        use crate::streamline::card_tests::Bench;
        const N: u32 = 16;
        let bench = Bench::software();
        let mut kit = Kit::create(&bench.device).unwrap();
        let pass = Pass { frame: 1, size: [N; 2], material: [1, 2, 3] };
        let set = kit.begin(pass).unwrap();
        for (i, snapshot) in set.snapshot.iter().enumerate() {
            // (The normal's bytes; left half and right half face elsewhere.)
            bench.fill(snapshot, D3D12_RESOURCE_STATE_COPY_DEST, |x, _| if i == 1 { [200, if x < 8 { 0 } else { 255 }, 0, 128] } else { [90; 4] });
        }
        let mut rays = vec![3f32.to_bits(); 4 + (N * N) as usize];
        rays[..4].copy_from_slice(&[N, N, 1, 1]);
        let at = |x: u32, y: u32| (y * N + x) as usize;
        rays[4 + at(3, 3)] = 65504f32.to_bits();
        rays[4 + at(5, 5)] = (-1f32).to_bits();
        rays[4 + at(6, 5)] = 9f32.to_bits();
        rays[4 + at(10, 10)] = 0;
        let rays = bench.storage(&rays);
        let mut constants = [0u32; 20];
        constants[..2].copy_from_slice(&[N; 2]);
        (constants[2], constants[3]) = (1f32.to_bits(), 1f32.to_bits());
        (constants[4], constants[9], constants[14]) = (1f32.to_bits(), 1f32.to_bits(), 1f32.to_bits());
        constants[18] = HAS_DISTANCE;
        let mut out = None;
        // SAFETY: a live buffer.
        let address = unsafe { rays.GetGPUVirtualAddress() };
        bench.run(|list| out = kit.dispatch(list, pass, constants, None, Some(address)));
        let distance = out.unwrap().distance.unwrap();
        let seen = bench.texels::<2>(&distance, REST).into_iter().map(u16::from_le_bytes).collect::<Vec<_>>();
        // Half floats: 3, 65504, 9.
        assert_eq!(seen[at(0, 0)], 0x4200);
        assert_eq!(seen[at(3, 3)], 0x7BFF);
        assert!([0x4200, 0x4880].contains(&seen[at(5, 5)]), "a neighbour's: {:#x}", seen[at(5, 5)]);
        assert_eq!(seen[at(10, 10)], 0);
    }
}
