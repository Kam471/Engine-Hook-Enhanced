//! Direct compute work laid out as a single tall column. Dispatch in pieces
//! the desktop API accepts. Keep the original Y for group and global thread
//! IDs. Never shift group-local IDs or the other axes.
//! No change to the root signature, shader store, or ordinary dispatches.

use super::stage::{emit_panic, translator};
use super::{ComputePipelinePlan, PixelForm, ShaderStage, stage_key};
use enginehook_decompiler::clean::{Clean, Def, Input, Op, Stage, Stmt, Ty, Value};
use enginehook_decompiler::engine::Stopped;
use std::sync::OnceLock;
use windows::Win32::Graphics::Direct3D12::{
    D3D12_COMPUTE_PIPELINE_STATE_DESC, D3D12_PIPELINE_STATE_FLAGS, D3D12_SHADER_BYTECODE,
    ID3D12Device, ID3D12GraphicsCommandList, ID3D12PipelineState, ID3D12RootSignature,
};

// Same upper bound on total groups as the existing one-dimensional X path.
pub(crate) const LIMIT: u32 = 65_535;
pub(crate) const MAX: u32 = enginehook_decompiler::range::MAX_COMPUTE_GROUPS_XY;
pub(crate) fn supports([x, y, z]: [u32; 3]) -> bool {
    x == 1 && z == 1 && (LIMIT + 1..=MAX).contains(&y)
}

fn stopped(reason: &str) -> Stopped {
    Stopped {
        name: "dispatch-y-offset",
        why: reason.to_owned(),
    }
}

/// Run in the translator's checked tuning step, after any ordinary shader
/// tuning. Keep every reference to the old value, including resource indices
/// and branch conditions. Install the two additions before their first use.
pub(super) fn rebase(p: &mut Clean, base: u32) -> Result<(), Stopped> {
    let Stage::Compute { threads } = p.stage else {
        return Err(stopped("expected compute"));
    };
    if base == 0 {
        return Ok(());
    }
    let offset = base
        .checked_mul(threads[1])
        .ok_or_else(|| stopped("thread id overflow"))?;
    let mut prefix = Vec::new();
    for i in 0..p.values.len() {
        let old = p.values[i];
        let shift = match old.op {
            Op::Input(Input::GroupId(1)) => base,
            Op::Input(Input::DispatchThread(1)) => offset,
            _ => continue,
        };
        if old.ty != Ty::U32 && old.ty != Ty::I32 {
            return Err(stopped("non-integer compute coordinate"));
        }
        let local = p.add(old);
        let add = p.add(Def {
            op: Op::Constant(shift),
            ty: old.ty,
            args: [Value::NONE; 4],
            uniform: true,
            precise: false,
            place: u32::MAX,
        });
        p.values[i] = Def {
            op: Op::IntAdd,
            args: [local, add, Value::NONE, Value::NONE],
            ..old
        };
        prefix.push(Stmt::Let(Value(i as u32)));
    }
    p.bodies[p.main.0 as usize].splice(..0, prefix);
    Ok(())
}

type Variant = OnceLock<Result<ID3D12PipelineState, String>>;

/// Original compute input outlives the temporary creation descriptor. The
/// variant table is allocated only on first use. It retains its PSOs with
/// the owning title pipeline, just like the ordinary masked forms.
pub(crate) struct Source {
    device: ID3D12Device,
    root: ID3D12RootSignature,
    bytes: Box<[u8]>,
    node: u32,
    flags: D3D12_PIPELINE_STATE_FLAGS,
    variants: OnceLock<Box<[Variant]>>,
}

impl Source {
    pub(crate) fn new(device: &ID3D12Device, plan: &ComputePipelinePlan<'_>) -> Self {
        Self {
            device: device.clone(),
            root: plan.root_signature.raw().clone(),
            bytes: plan.stage.bytes.into(),
            node: plan.node_mask,
            flags: plan.flags,
            variants: OnceLock::new(),
        }
    }

    fn make(&self, base: u32) -> Result<ID3D12PipelineState, String> {
        let key = stage_key(&self.bytes, PixelForm::default());
        let program = emit_panic::scope("tall compute", &key, self.bytes.len(), || {
            translator::compute_at_y(&self.bytes, base)
        })
        .map_err(|e| format!("{}: {}", e.name, e.why))?;
        if program.stage != ShaderStage::Compute || program.dxil.is_empty() {
            return Err("invalid compute stage".into());
        }
        crate::descriptor::immediate::sync();
        let desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
            // SAFETY: same borrowed root interface as in Pipeline::build_compute.
            // The owning reference lives throughout CreateComputePipelineState.
            pRootSignature: unsafe { std::mem::transmute_copy(&self.root) },
            CS: D3D12_SHADER_BYTECODE {
                pShaderBytecode: program.dxil.as_ptr().cast(),
                BytecodeLength: program.dxil.len(),
            },
            NodeMask: self.node,
            Flags: self.flags,
            ..Default::default()
        };
        // SAFETY: bytecode and root are live and the new shader has the exact
        // same bindings. No other fields contain pointers.
        let state = unsafe { self.device.CreateComputePipelineState(&desc) }
            .map_err(|e| format!("computing the Y-offset pipeline: {e}"))?;
        tracing::info!(base, "tall dispatch: compiled offset variant");
        Ok(state)
    }

    /// Resolve all PSOs before recording even the first part, so on a failure
    /// nothing partial is submitted. Only one thread makes any given variant.
    pub(crate) fn record(
        &self,
        list: &ID3D12GraphicsCommandList,
        original: &ID3D12PipelineState,
        height: u32,
    ) -> Result<(), String> {
        if !supports([1, height, 1]) {
            return Err("outside tall dispatch range".into());
        }
        let variants = self
            .variants
            .get_or_init(|| (1..MAX.div_ceil(LIMIT)).map(|_| OnceLock::new()).collect());
        let mut rest = Vec::with_capacity((height.div_ceil(LIMIT) - 1) as usize);
        for (slot, base) in variants.iter().zip((LIMIT..height).step_by(LIMIT as usize)) {
            let pso = slot
                .get_or_init(|| self.make(base))
                .as_ref()
                .map_err(Clone::clone)?;
            rest.push(pso);
        }
        record_parts(list, original, &rest, height);
        Ok(())
    }
}

/// Binds and restores PSOs only. All use the same root signature. Each
/// piece owns distinct logical group IDs [base, base + count).
pub(crate) fn record_parts(
    list: &ID3D12GraphicsCommandList,
    original: &ID3D12PipelineState,
    rest: &[&ID3D12PipelineState],
    height: u32,
) {
    debug_assert!(height > 0 && height <= MAX && rest.len() + 1 == height.div_ceil(LIMIT) as usize);
    // SAFETY: an open compute-capable list, with live PSOs supplied by
    // the bound pipeline. No call exceeds the documented group limit.
    unsafe {
        list.Dispatch(1, height.min(LIMIT), 1);
        for (i, pso) in rest.iter().enumerate() {
            let base = (i as u32 + 1) * LIMIT;
            list.SetPipelineState(*pso);
            list.Dispatch(1, (height - base).min(LIMIT), 1);
        }
        if !rest.is_empty() {
            list.SetPipelineState(original);
        }
    }
}

#[cfg(test)]
#[path = "tall_address_tests.rs"]
mod address;
#[cfg(test)]
pub(crate) use address::overlapping_y_program;

#[cfg(test)]
pub(crate) fn test_column(base: u32) -> Vec<u8> {
    use enginehook_decompiler::clean::{Sampler, check, text};
    use enginehook_decompiler::engine::{self, Samplers};
    struct NoneNeeded;
    impl Samplers for NoneNeeded {
        fn slot(&self, _: &Sampler, _: bool) -> Result<u32, &'static str> {
            panic!("no sampler expected")
        }
    }
    // Distinct sources for the address and value: a wrong offset to either
    // DispatchThread or GroupId leaves gaps or incorrect answers.
    let mut p = text::parse(
        "program { stage: Compute { threads: [1, 4, 1] }, wave: 64 }
r0 = { class: Write, shape: Bytes, element: None, channels: 0, bound: Root { slot: 0 } }
%0 = Input(GroupId(1)) : u32 uniform
%1 = Input(DispatchThread(1)) : u32
%2 = Input(ThreadInGroup(1)) : u32
{
%3 = ShiftLeft %0 2u : u32 uniform
%4 = IntAdd %3 %2 : u32
%5 = IntAdd %4 1u : u32
%6 = ShiftLeft %1 2u : u32
do Access({ on: { resource: r0 }, at: Bytes(at %6), what: Store { mask: 1, data: %5 } }) : u32
}",
    )
    .unwrap();
    check::check(&p).unwrap();
    rebase(&mut p, base).unwrap();
    check::check(&p).unwrap();
    engine::write(
        &p,
        translator::card(None),
        &NoneNeeded,
        &mut Default::default(),
    )
    .unwrap()
    .dxil
}

#[test]
fn tall_dispatch_covers_the_last_group_at_each_boundary() {
    for n in [65_536, 130_777, 131_070, 131_071, 136_724, 140_559, 140_950, 327_676, MAX] {
        assert!(supports([1, n, 1]));
        let mut at = 0;
        for base in (0..n).step_by(LIMIT as usize) {
            assert_eq!(at, base);
            at += (n - base).min(LIMIT);
        }
        assert_eq!(at, n);
    }
    assert_eq!(130_777 - LIMIT, 65_242);
}

#[test]
fn tall_dispatch_rejects_non_columns_and_heights_outside_the_supported_range() {
    for other in [
        [1, 0, 1],
        [1, LIMIT, 1],
        [2, 130_777, 1],
        [1, 130_777, 2],
        [1, MAX + 1, 1],
        [1, u32::MAX, 1],
    ] {
        assert!(!supports(other));
    }
}
