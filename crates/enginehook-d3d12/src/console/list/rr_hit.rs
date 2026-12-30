//! Behind each compute dispatch of the title: when it was the resolve of its
//! reflections, how far mirrored light went is kept for Ray Reconstruction
//! ([`crate::streamline::hit`]), and the title's compute state is bound again.
//! Without Ray Reconstruction this is one relaxed load.

use super::*;
use crate::streamline::hit;

/// The title's dispatch was just recorded on `this`, whose host list is `native`.
#[inline]
pub(super) fn after_dispatch(this: This, native: &windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList) {
    if hit::watched() {
        keep(this, native);
    }
}

fn keep(this: This, native: &windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList) {
    let Some(list) = this_ref(this) else { return };
    let bound = list.carry.get();
    if list.draw.reflection_pass() != hit::RESOLVE || !bound.can_restore_compute(list.bias_list.is_some()) {
        return;
    }
    let tables = [hit::SHARED_TABLE, hit::OWN_TABLE].map(|param| bound.compute.first_word(param));
    let [Some(shared), Some(own)] = tables else { return };
    // SAFETY: a live, open host list; the title's dispatch just read these
    // tables from the heaps bound on it.
    if unsafe { hit::keep(native, shared, own) }
        && let Err(shape) = bound.apply_compute(native, list.bias_list.as_ref())
    {
        refuse_shape(this, console_slot::DISPATCH, shape);
    }
}
