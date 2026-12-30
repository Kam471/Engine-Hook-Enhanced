//! Behind each compute dispatch of the title: when it was the resolve of its
//! reflections, how far mirrored light went is kept for Ray Reconstruction
//! ([`crate::streamline::hit`]), and the title's compute state is bound again.
//! With Beer's raw reflections the same behind the dispatch, or the draw
//! ([`after_draw`]), that reads the rays right after they were traced.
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
    let program = list.draw.reflection_pass();
    if ![hit::RESOLVE, hit::BEHIND].contains(&program) || !bound.can_restore_compute(list.bias_list.is_some()) {
        return;
    }
    if program == hit::BEHIND {
        let Some(own) = bound.compute.first_word(hit::OWN_TABLE) else { return };
        // SAFETY: as below.
        if unsafe { hit::keep_raw(native, own, None) } {
            again(this, bound.apply_compute(native, list.bias_list.as_ref()));
        }
        return;
    }
    let tables = [hit::SHARED_TABLE, hit::OWN_TABLE].map(|param| bound.compute.first_word(param));
    let [Some(shared), Some(own)] = tables else { return };
    // SAFETY: a live, open host list; the title's dispatch just read these
    // tables from the heaps bound on it.
    if unsafe { hit::keep(native, shared, own) } {
        again(this, bound.apply_compute(native, list.bias_list.as_ref()));
    }
}

fn again(this: This, done: std::result::Result<(), &'static str>) {
    if let Err(shape) = done {
        refuse_shape(this, console_slot::DISPATCH, shape);
    }
}

/// The title's draw was just recorded on `this`, whose host list is `native`.
#[inline]
pub(super) fn after_draw(this: This, native: &windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList) {
    if hit::watched() && crate::streamline::raw_wanted() {
        keep_drawn(this, native);
    }
}

fn keep_drawn(this: This, native: &windows::Win32::Graphics::Direct3D12::ID3D12GraphicsCommandList) {
    let Some(list) = this_ref(this) else { return };
    if !list.draw.behind_rays() {
        return;
    }
    let bound = list.carry.get();
    if !bound.can_restore_pipeline(list.bias_list.is_some()) || bound.query_open() {
        return;
    }
    let (Some(own), Some(picture)) = (bound.graphics.first_word(hit::OWN_TABLE), bound.picture()) else { return };
    // SAFETY: a live, open host list; the title's draw just read this table from
    // the heaps bound on it.
    if unsafe { hit::keep_raw(native, own, Some(picture)) } {
        again(this, bound.apply_compute(native, list.bias_list.as_ref()));
    }
}
