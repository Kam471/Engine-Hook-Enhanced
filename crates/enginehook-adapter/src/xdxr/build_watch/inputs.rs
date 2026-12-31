//! Measuring build with the diagnostics feature only: every vertex, index and box range a build reads is
//! asked of the book when the build is recorded, and one that is not there is
//! logged at once, with the bytes asked and given.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex, PoisonError};

use enginehook_contract::plan::{Plan, Purpose};
use enginehook_core::resources::{Backend, ResourceBook};

use super::{LOGGED_MOST, Range, Role, lock};
use crate::bvh_memory::covering;
use crate::xdxr::Planned;

/// The upload buffers' index addresses already told.
static TOLD_UPLOADS: LazyLock<Mutex<HashSet<u64>>> = LazyLock::new(Mutex::default);

/// Asks the book for `ranges`, [`super::sources`]'s answer for `entries`.
pub(in crate::xdxr) fn ask<B: Backend>(book: &ResourceBook<B>, list: usize, entries: &[Planned], ranges: &[Vec<Range>]) {
    for (planned, ranges) in entries.iter().zip(ranges) {
        for range in ranges {
            if let Some(given) = short(book, range) {
                missing(book, list, planned.entry.dest, range, given);
            } else if range.role == Role::Indices && in_upload(book, range.start) {
                first_upload(book, planned.entry.dest, range);
            }
        }
    }
}

/// The bytes the book gives from `range`'s start when they are fewer than the
/// build reads: 0 when nothing live starts or lies there.
fn short<B: Backend>(book: &ResourceBook<B>, range: &Range) -> Option<u64> {
    if range.asked == 0 || covering(book, range.start, range.asked).is_some() {
        return None;
    }
    Some(covering(book, range.start, 1).map_or(0, |held| held.range().1 - range.start))
}

/// Whether `address` lies in a live upload buffer.
fn in_upload<B: Backend>(book: &ResourceBook<B>, address: u64) -> bool {
    let mut upload = false;
    book.gpu_hits(address, |_, view| {
        upload |= matches!(view.plan, Plan::Buffer(buffer) if matches!(buffer.purpose, Purpose::Upload { .. }));
    });
    upload
}

/// The first build that reads the indices at this address, told once: the
/// only buffers whose GPU address and CPU address are both at hand, so a run
/// shows that their builds happened and read the GPU one.
fn first_upload<B: Backend>(book: &ResourceBook<B>, dest: u64, range: &Range) {
    let mut told = TOLD_UPLOADS.lock().unwrap_or_else(PoisonError::into_inner);
    if told.len() == LOGGED_MOST as usize || !told.insert(range.start) {
        return;
    }
    drop(told);
    tracing::info!(
        structure = %format_args!("{dest:#x}"),
        frame = book.freed().frame(),
        address = %format_args!("{:#x}", range.start),
        bytes = range.asked,
        "build watch: first build that reads these indices, in an upload buffer"
    );
}

#[cold]
fn missing<B: Backend>(book: &ResourceBook<B>, list: usize, dest: u64, range: &Range, given: u64) {
    let mut watch = lock();
    watch.missing += 1;
    if watch.logged == LOGGED_MOST {
        return;
    }
    watch.logged += 1;
    drop(watch);
    tracing::error!(
        structure = %format_args!("{dest:#x}"),
        list = %format_args!("{list:#x}"),
        frame = book.freed().frame(),
        what = ?range.role,
        geometry = range.geometry,
        address = %format_args!("{:#x}", range.start),
        asked = range.asked,
        given,
        "build watch: a structure build reads memory that is not there"
    );
}
