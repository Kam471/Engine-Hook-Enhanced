//! Measuring build only: what every recorded acceleration structure build
//! reads and writes, so that a page fault names the build and the buffer it
//! belongs to. Nothing here decides anything.
//!
//! The capacity checks ([`super::capacity`]) cover what a build writes. Two
//! things it reads were covered by nothing: the title's vertices and indices,
//! and the bottom-level structures an instance list names. The structures are
//! looked up when the build is recorded ([`top_level`]), and one that is not
//! there is logged at once, by name. The vertices and indices are asked of the
//! book only with the diagnostics feature as well (`inputs`): a question by
//! address visits every shard of the book, and the hundreds of them a frame
//! were in the figures of every measuring build. The index values are written
//! on the card: a wrong one shows only as a fault past the end of the vertices,
//! which [`lines`] places against the last [`KEPT`] builds after the device is
//! lost.

use std::collections::{HashMap, VecDeque};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};

use enginehook_contract::accel::{ACCEL_FLAG_PERFORM_UPDATE, AccelGeometry};
use enginehook_core::resources::{Backend, ResourceBook};

use super::Planned;
use super::decode::Level;
use crate::bvh_memory::instance_rows::Odd;
use crate::bvh_memory::{Presence, presence, structure_bytes};

#[cfg(feature = "diagnostics")]
pub(super) mod inputs;

/// Recorded builds and copies kept, newest last: several frames at the
/// title's 1,024 builds a frame.
const KEPT: usize = 8192;
/// Lines logged at the record call, at most.
const LOGGED_MOST: u32 = 64;
/// Lines on odd instance lists, at most.
const ODD_MOST: u32 = 16;
/// Ranges told whole in the report.
const TOLD: usize = 24;
/// Lists told in the report, newest first.
const LISTS_TOLD: usize = 12;
/// `DXGI_FORMAT_R16_UINT`.
const R16_UINT: u32 = 57;
/// The unit a fault address is known to: the card reports the page.
const PAGE: u64 = 4096;
/// How far past its end a range without indices is still told.
const PAST: u64 = 1 << 20;

/// What a build does with a range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The structure it writes.
    Result,
    /// The structure it starts from.
    From,
    Scratch,
    Vertices,
    /// The 128 bytes before quantized vertices.
    VertexHeader,
    Indices,
    /// Meshlet-packed indices: their real length is on the card alone.
    PackedIndices,
    /// Our decode pass's outputs.
    DecodedVertices,
    DecodedIndices,
    Boxes,
    Instances,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Build,
    Update,
    Rehydrate,
    Copy,
    TopLevel,
}

/// One range a build reads or writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub role: Role,
    pub geometry: u32,
    pub start: u64,
    pub asked: u64,
    /// Bytes an index of the geometry's format can reach from `start`; the
    /// asked bytes where no index chooses the place.
    pub reach: u64,
}

impl Range {
    fn plain(role: Role, geometry: usize, start: u64, asked: u64) -> Self {
        Self { role, geometry: geometry as u32, start, asked, reach: asked }
    }

    /// The vertices of `count` rows of `stride`, read through 16-bit, 32-bit
    /// or no indices.
    fn vertices(role: Role, geometry: usize, start: u64, count: u32, stride: u64, index: Option<u32>) -> Self {
        let asked = u64::from(count) * stride;
        let reach = match index {
            None => asked,
            Some(R16_UINT) => asked.max((1 << 16) * stride),
            Some(_) => asked.max((1 << 32) * stride),
        };
        Self { reach, ..Self::plain(role, geometry, start, asked) }
    }

    /// How the page at `page` lies to this range: inside, or so many bytes
    /// past its end within reach.
    pub fn place(&self, page: u64) -> Option<Place> {
        let end = self.start.saturating_add(self.asked);
        if page < end && page + PAGE > self.start {
            return Some(Place::Inside);
        }
        let reach = self.start.saturating_add(self.reach.max(self.asked.saturating_add(PAST)));
        (page >= end && page < reach).then(|| Place::Past(page - end))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    Inside,
    Past(u64),
}

/// One recorded build or copy.
struct Event {
    kind: Kind,
    /// The title's list, as the GPU trail names it.
    list: usize,
    frame: u64,
    order: u64,
    ranges: Vec<Range>,
}

#[derive(Default)]
struct Watch {
    events: VecDeque<Event>,
    order: u64,
    /// The structures a build, a copy or a rehydrate was recorded into, with
    /// the frame of the last one that was not an update.
    written: HashMap<u64, u64>,
    /// The structures each instance list names, until its build.
    named: HashMap<u64, Vec<u64>>,
    logged: u32,
    /// Structures a list named that were not there, and in a diagnostics build
    /// the inputs too.
    missing: u64,
    /// Lines on odd instance lists, and whether one was on empty rows alone.
    odd_told: u32,
    empty_told: bool,
}

static WATCH: LazyLock<Mutex<Watch>> = LazyLock::new(Mutex::default);

fn lock() -> MutexGuard<'static, Watch> {
    WATCH.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What `geometries` make the card read, before the decode pass puts its own
/// outputs in place of the sources.
pub fn geometry_ranges(geometries: &[AccelGeometry]) -> Vec<Range> {
    let mut out = Vec::with_capacity(geometries.len() * 2);
    for (i, geometry) in geometries.iter().enumerate() {
        match geometry {
            AccelGeometry::Aabbs(a) => out.push(Range::plain(Role::Boxes, i, a.buffer, a.count * a.stride)),
            AccelGeometry::Triangles(t) => {
                let format = t.index.map(|index| index.format);
                match t.decode.positions {
                    // The pass reads every row by its number, not by an index.
                    Some(q) => {
                        out.push(Range::plain(Role::VertexHeader, i, q.header, 128));
                        out.push(Range::vertices(Role::Vertices, i, q.vertices, t.vertex_count, u64::from(q.stride), None));
                    }
                    None => out.push(Range::vertices(Role::Vertices, i, t.vertex_buffer, t.vertex_count, t.vertex_stride, format)),
                }
                match (t.decode.indices, t.index) {
                    // Its header, and one word a triangle at the least.
                    (Some(p), index) => {
                        let triangles = index.map_or(0, |index| u64::from(index.count / 3));
                        out.push(Range::plain(Role::PackedIndices, i, p.buffer, 12 + 4 * triangles));
                    }
                    (None, Some(index)) => {
                        let size = if index.format == R16_UINT { 2 } else { 4 };
                        out.push(Range::plain(Role::Indices, i, index.buffer, u64::from(index.count) * size));
                    }
                    (None, None) => {}
                }
            }
        }
    }
    out
}

/// The outputs of the decode pass the build then reads: `before` is what
/// [`geometry_ranges`] said of the same geometries ahead of it.
pub fn decoded_ranges(before: &[Range], geometries: &[AccelGeometry]) -> Vec<Range> {
    let geometry = |range: &Range| match geometries.get(range.geometry as usize) {
        Some(AccelGeometry::Triangles(t)) => Some(*t),
        _ => None,
    };
    before
        .iter()
        .filter_map(|range| {
            let (t, i) = (geometry(range)?, range.geometry as usize);
            match range.role {
                Role::VertexHeader => {
                    let format = t.index.map(|index| index.format);
                    Some(Range::vertices(Role::DecodedVertices, i, t.vertex_buffer, t.vertex_count, t.vertex_stride, format))
                }
                Role::PackedIndices => t.index.map(|index| Range::plain(Role::DecodedIndices, i, index.buffer, u64::from(index.count) * 2)),
                _ => None,
            }
        })
        .collect()
}

/// What a batch's bottom-level entries read of the title's; to be called once
/// per batch, before its decode pass is recorded.
pub(super) fn sources(entries: &[Planned], geometries: &[AccelGeometry]) -> Vec<Vec<Range>> {
    let of = |planned: &Planned| match planned.level {
        Level::Bottom { count, .. } => geometry_ranges(&geometries[planned.start..planned.start + count as usize]),
        Level::Top { .. } => Vec::new(),
    };
    entries.iter().map(of).collect()
}

/// The batch went on the title's list. `before` is [`sources`]'s answer.
pub(super) fn recorded<B: Backend>(
    book: &ResourceBook<B>,
    list: usize,
    rehydrate: bool,
    entries: &[Planned],
    geometries: &[AccelGeometry],
    before: Vec<Vec<Range>>,
) {
    let frame = book.freed().frame();
    for (planned, mut ranges) in entries.iter().zip(before) {
        let entry = &planned.entry;
        let update = planned.flags & ACCEL_FLAG_PERFORM_UPDATE != 0;
        let (kind, result) = match planned.level {
            Level::Top { instance_descs, count } => {
                top_level(book, list, entry.dest, instance_descs);
                ranges.push(Range::plain(Role::Instances, 0, instance_descs, u64::from(count) * 64));
                (Kind::TopLevel, structure_bytes(entry.dest).unwrap_or(0))
            }
            Level::Bottom { count, .. } => {
                let decoded = decoded_ranges(&ranges, &geometries[planned.start..planned.start + count as usize]);
                ranges.extend(decoded);
                let kind = if rehydrate { Kind::Rehydrate } else if update { Kind::Update } else { Kind::Build };
                (kind, structure_bytes(entry.dest).unwrap_or(0))
            }
        };
        ranges.push(Range::plain(Role::Result, 0, entry.dest, result));
        if entry.scratch != 0 {
            ranges.push(Range::plain(Role::Scratch, 0, entry.scratch, 1));
        }
        keep(kind, list, frame, entry.dest, ranges);
    }
}

/// The frames since `source` was built whole, when they are fewer than the
/// two the title waits before it reads a compacted size: the size it gave
/// the copy's destination is then of an earlier content.
fn rebuilt_since(watch: &Watch, source: u64, frame: u64) -> Option<u64> {
    let since = frame.saturating_sub(*watch.written.get(&source)?);
    (since < 2).then_some(since)
}

/// A compacting copy `dest <- source` went on the title's list.
pub(super) fn copied<B: Backend>(book: &ResourceBook<B>, list: usize, dest: u64, source: u64) {
    let frame = book.freed().frame();
    let range = |role, at| Range::plain(role, 0, at, structure_bytes(at).unwrap_or(0));
    let (to, from) = (range(Role::Result, dest), range(Role::From, source));
    let mut watch = lock();
    let since = rebuilt_since(&watch, source, frame).filter(|_| watch.logged < LOGGED_MOST);
    watch.logged += u32::from(since.is_some());
    drop(watch);
    if let Some(since) = since {
        tracing::error!(
            structure = %format_args!("{dest:#x}"),
            source = %format_args!("{source:#x}"),
            list = %format_args!("{list:#x}"),
            frame,
            frames_since_build = since,
            given = to.asked,
            source_bytes = from.asked,
            "build watch: a compacting copy of a structure built again after its size was asked"
        );
    }
    keep(Kind::Copy, list, frame, dest, vec![to, from]);
}

fn keep(kind: Kind, list: usize, frame: u64, dest: u64, ranges: Vec<Range>) {
    let mut watch = lock();
    if watch.events.len() == KEPT {
        watch.events.pop_front();
    }
    watch.order += 1;
    let order = watch.order;
    watch.events.push_back(Event { kind, list, frame, order, ranges });
    if kind == Kind::Update {
        watch.written.entry(dest).or_insert(frame);
    } else {
        watch.written.insert(dest, frame);
    }
}

/// The title freed the structure at `va`: the next one there is unwritten.
pub(crate) fn freed(va: u64) {
    lock().written.remove(&va);
}

/// The title wrote the instance list at `descs`, which names `structures`.
pub(crate) fn listed(descs: u64, structures: impl Iterator<Item = u64>) {
    let mut named: Vec<u64> = structures.collect();
    named.sort_unstable();
    named.dedup();
    lock().named.insert(descs, named);
}

/// The instance list the title is about to write has rows a card may not take.
/// A row of no structure alone is legal: it is counted, not logged as a fault.
#[cold]
pub(crate) fn odd_rows(odd: &Odd) {
    let fault = odd.not_finite + odd.not_aligned != 0;
    let mut watch = lock();
    if watch.odd_told == ODD_MOST || (!fault && watch.empty_told) {
        return;
    }
    watch.odd_told += 1;
    watch.empty_told |= !fault;
    drop(watch);
    let (row, structure) = odd.first.unwrap_or_default();
    tracing::error!(
        rows = odd.rows,
        matrix_not_finite = odd.not_finite,
        structure_not_aligned = odd.not_aligned,
        no_structure = odd.no_structure,
        first_row = row,
        first_structure = %format_args!("{structure:#x}"),
        "build watch: an instance list has rows a card may not take"
    );
}

/// A top-level build reads the structures its list names: each must stand in
/// the book, or wait there as freed, and hold a structure.
fn top_level<B: Backend>(book: &ResourceBook<B>, list: usize, dest: u64, descs: u64) {
    let Some(named) = lock().named.remove(&descs) else { return };
    let (mut gone, mut unwritten, mut waiting) = (Vec::new(), Vec::new(), 0u32);
    for at in &named {
        match presence(*at) {
            Presence::Published if !lock().written.contains_key(at) => unwritten.push(*at),
            Presence::Published => {}
            Presence::Waiting => waiting += 1,
            Presence::Unknown => gone.push(*at),
        }
    }
    if gone.is_empty() && unwritten.is_empty() {
        return;
    }
    let mut watch = lock();
    watch.missing += (gone.len() + unwritten.len()) as u64;
    if watch.logged == LOGGED_MOST {
        return;
    }
    watch.logged += 1;
    drop(watch);
    let first = |all: &[u64]| all.iter().take(8).map(|at| format!("{at:#x}")).collect::<Vec<_>>().join(" ");
    tracing::error!(
        structure = %format_args!("{dest:#x}"),
        list = %format_args!("{list:#x}"),
        frame = book.freed().frame(),
        names = named.len(),
        not_there = gone.len(),
        never_built = unwritten.len(),
        freed_and_waiting = waiting,
        first_not_there = %first(&gone),
        first_never_built = %first(&unwritten),
        "build watch: a top-level build names structures that are not there or were never built"
    );
}

/// The report after a device loss: the builds the fault address lies in or
/// just past, and what each of the last lists built.
pub(crate) fn lines() -> Vec<String> {
    let fault = enginehook_d3d12::measure::dred::page_fault().map(|fault| fault.va).filter(|va| *va != 0);
    match WATCH.try_lock() {
        Ok(watch) => report(&watch, fault),
        Err(_) => vec!["build watch: in use by a recording thread, not told".to_owned()],
    }
}

fn report(watch: &Watch, fault: Option<u64>) -> Vec<String> {
    let mut out = vec![format!(
        "build watch: {} builds and copies recorded, the last {} kept; {} {} were not there when recorded",
        watch.order,
        watch.events.len(),
        watch.missing,
        if cfg!(feature = "diagnostics") { "inputs" } else { "structures named by a list (vertices and indices not asked)" }
    )];
    if let Some(va) = fault {
        let page = va & !(PAGE - 1);
        let mut near: Vec<(Place, &Event, &Range)> = watch
            .events
            .iter()
            .flat_map(|event| event.ranges.iter().filter_map(move |range| Some((range.place(page)?, event, range))))
            .collect();
        near.sort_by_key(|(place, event, _)| (*place, u64::MAX - event.order));
        out.push(format!("build watch: page fault at {va:#x}: {} recorded ranges hold it or end before it within reach", near.len()));
        for (place, event, range) in near.into_iter().take(TOLD) {
            let place = match place {
                Place::Inside => "inside".to_owned(),
                Place::Past(bytes) => format!("{bytes} B past the end of"),
            };
            let structure = event.ranges.iter().find(|r| r.role == Role::Result).map_or(0, |r| r.start);
            out.push(format!(
                "build watch: the fault is {place} {:?} of geometry {} at {:#x} ({} B), {:?} of {structure:#x}, list={:#x} frame={} order={}",
                range.role, range.geometry, range.start, range.asked, event.kind, event.list, event.frame, event.order
            ));
        }
    } else {
        out.push("build watch: the runtime gave no fault address".to_owned());
    }
    let mut lists: Vec<(usize, u64, [u32; 5], u64, u64)> = Vec::new();
    for event in watch.events.iter().rev() {
        let at = match lists.iter().position(|l| (l.0, l.1) == (event.list, event.frame)) {
            Some(at) => at,
            None if lists.len() == LISTS_TOLD => break,
            None => {
                lists.push((event.list, event.frame, [0; 5], event.order, event.order));
                lists.len() - 1
            }
        };
        lists[at].2[event.kind as usize] += 1;
        lists[at].3 = event.order;
    }
    for (list, frame, [builds, updates, rehydrates, copies, tops], first, last) in lists {
        out.push(format!(
            "build watch: list={list:#x} frame={frame}: {builds} builds, {updates} updates, {rehydrates} rehydrates, {copies} copies, {tops} top-level, order {first}..{last}"
        ));
    }
    out
}

#[cfg(test)]
mod tests;
