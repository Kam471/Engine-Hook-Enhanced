//! The loads of an upgrade: its units looked up in the converted store, one
//! DirectStorage load for each, and the stop that names a unit the conversion
//! did not store (`stored-texture-missing`).


use enginehook_contract::proof::Proof;
use enginehook_contract::refusal::{Refusal, Value};
use enginehook_core::resources::Key;
use enginehook_telemetry::{count, timed};

use super::capture::EngineReads;
use super::engine::{SLOT_MISMATCH, refuse};
use super::residency::{Current, held_from};
use super::stream::{self, LayoutRecord};
use crate::device::DeviceOwner;
use crate::dstorage::title::com;

/// The destination of one upgrade: the texture's key, the slot's whole-chain
/// plan and the texture's top mip.
#[derive(Clone, Copy)]
pub(super) struct Dest {
    pub(super) key: Key,
    pub(super) plan: enginehook_contract::plan::TexturePlan,
    pub(super) host_top: u32,
}

/// Names what the texture `key` holds ([`super::residency::content`]).
pub(super) fn name(owner: &DeviceOwner, key: Key, content: enginehook_core::resources::Content) -> Result<(), Refusal> {
    use enginehook_d3d12::resource::HostResource;
    owner.book().with(key, |host, _| match host {
        HostResource::Texture(host) => {
            host.resident().name(content);
            Ok(())
        }
        _ => Err(SLOT_MISMATCH),
    })?
}

/// `read` without the mips the slot's texture `now` holds already: they are
/// copied from it, or stay in it. The engine reads the whole prefix of the file
/// for a small state, because its old block goes.
pub(super) fn lacking(
    owner: &DeviceOwner,
    now: Option<Current>,
    content: enginehook_core::resources::Content,
    record: &LayoutRecord,
    shape: &stream::StreamTexture,
    read: stream::StreamRead,
) -> Result<stream::StreamRead, Refusal> {
    let Some(now) = now.filter(|_| enginehook_telemetry::ab_on!("copy-held-levels", true)) else { return Ok(read) };
    let Some(from) = held_from(owner, now.key, content, read.first_mip, shape.desc.mips)? else { return Ok(read) };
    Ok(read_until(record, shape, read, from))
}

/// `read` up to the mip before `from`, when that leaves whole units (pure).
/// A cube's read stays: each of its states is an image of its own in the file.
pub(super) fn read_until(record: &LayoutRecord, shape: &stream::StreamTexture, read: stream::StreamRead, from: u32) -> stream::StreamRead {
    use crate::dstorage::texture_store::units::{coarsest_mip, spans};
    if record.chains() || from <= read.first_mip || from > read.last_mip {
        return read;
    }
    let less = stream::StreamRead { last_mip: from - 1, ..read };
    let whole = coarsest_mip(record).and_then(|coarsest| spans(shape, less.top, less.first_mip, less.last_mip, coarsest));
    if whole.is_ok() { less } else { read }
}

/// The landing of the upgrade's mips into `dest`; answers the loads it
/// issued (0: every mip was still there).
#[allow(clippy::too_many_arguments)]
pub(super) fn load_mips(
    slot: usize,
    owner: &DeviceOwner,
    record: &LayoutRecord,
    shape: &stream::StreamTexture,
    read: stream::StreamRead,
    asked: EngineReads,
    dest: Dest,
    owed: &mut Proof,
) -> Result<u64, Refusal> {
    let key = dest.key;
    let (first, count) = (read.first_mip, read.last_mip - read.first_mip + 1);
    let mips = enginehook_d3d12::texture::Resident::mask(first, count);
    let EngineReads { queue, ref reads, ref submits, staging, image, .. } = asked;
    // A re-upgrade of mips the texture already holds (a downgrade that kept
    // it, or a dropped texture that came back): no read, no decode, no
    // upload. The engine's reads are dropped unread and its next status completes on
    // the proof of the producers that wrote what the view will name (reached, or in
    // flight): a texture that came back may still be getting the mips below these.
    let chain = u32::from(dest.plan.shape.mips);
    // Levels a thread of ours is still reading for an earlier ask count too.
    if super::residency::standing(owner, key, mips)?.is_some() {
        gate(owner, queue, key, first, chain, owed)?;
        count!(super::STREAM_RESIDENT);
        if crate::dstorage::on_demand::enabled() {
            count!(crate::dstorage::title::SERVED_UNREAD, reads.len() as u64);
        }
        return Ok(0);
    }
    let ids: Vec<crate::dstorage::texture_store::stored::ReadId> =
        // SAFETY: each held read keeps one reference to its file (dropped only by `drop_reads`
        // below).
        reads.iter().map(|(r, file)| crate::dstorage::texture_store::stored::ReadId::of(r, unsafe { &**file }, staging)).collect();
    let units = upgrade_units(shape, read, &dest.plan, record, &ids, submits)?;
    let served = timed!(super::STREAM_FIND_TIME, { serve_units(owner, &units) });
    if let Ok(Served::Missing(missing)) = &served {
        if crate::dstorage::on_demand::enabled()
            && missing.facts.is_some()
            && !units.units.is_empty()
            && (missing.refusal == crate::dstorage::texture_store::stored::TEXTURE_MISSING
                || missing.refusal == crate::dstorage::texture_store::stored::TEXTURE_UNKEYED)
        {
            // If only part of the upgrade is cached, reproduce the full request once.
            // Do not issue stored loads and CPU uploads to the same subresources.
            let count = units.units.len() as u64;
            let Ok(Served::Missing(missing)) = served else { return Err(crate::dstorage::texture_store::stored::TEXTURE_MISSING) };
            let fill = Fill { asked, shape: shape.clone(), ids, units, missing, desc: record.desc, top: read.top, mips, dest };
            super::cold::fill(owner, key, mips, fill)?;
            gate(owner, queue, key, first, chain, owed)?;
            return Ok(count);
        }
        // The held reads keep their files alive for the stop's names.
        // SAFETY: the reads still hold their file references: they are dropped after this stop,
        // which does not return.
        let paths = reads.iter().map(|(_, file)| unsafe { &**file }.path());
        missing_stop(missing, &record.desc, read, image as u64, &ids, paths)
    }
    // Every upgrade is a stored load: the engine's reads are never issued.
    let Served::Load(loads) = served? else { return Err(crate::dstorage::texture_store::stored::TEXTURE_MISSING) };
    if crate::dstorage::on_demand::enabled() {
        count!(crate::dstorage::title::SERVED_UNREAD, reads.len() as u64);
    }
    timed!(super::STREAM_ISSUE_TIME);
    let mut proof = Proof::NONE;
    for load in &loads {
        let load = host_load(load, &dest)?;
        let loaded = owner.book().load(key, &load)?;
        count!(super::STREAM_LOADS);
        crate::dstorage::piece_store::gpu::trace_load(slot as u64, &load, &loaded);
        proof = proof.and(loaded);
    }
    mark_resident(owner, key, mips, proof)?;
    gate(owner, queue, key, first, chain, owed)?;
    Ok(loads.len() as u64)
}

/// The status behind this upgrade waits for every level the slot will name:
/// those written or handed to the card by their proof, those a thread of ours
/// still works on by their tickets.
fn gate(owner: &DeviceOwner, queue: *mut com::Queue, key: Key, first: u32, chain: u32, owed: &mut Proof) -> Result<(), Refusal> {
    let standing = super::residency::standing(owner, key, super::residency::tail_mask(first, chain))?.ok_or(super::slot_view::NOT_RESIDENT)?;
    for ticket in standing.coming {
        com::push_coming(queue, ticket);
    }
    com::push_loaded(queue, standing.proof);
    *owed = owed.and(standing.proof);
    Ok(())
}

/// An upgrade no store has, taken off the title's thread ([`super::cold`]).
pub(super) struct Fill {
    asked: EngineReads,
    shape: stream::StreamTexture,
    ids: Vec<crate::dstorage::texture_store::stored::ReadId>,
    units: Units,
    missing: Missing,
    desc: [u8; 14],
    top: u32,
    /// The mask of its levels.
    mips: u32,
    dest: Dest,
}

// SAFETY: the reads hold a counted reference to each file, whose count and
// reads are for any thread; the queue is not touched here, and the staging
// addresses are never followed.
unsafe impl Send for Fill {}

impl Fill {
    /// Reads, decodes and uploads the levels and marks them; their proof.
    pub(super) fn run(mut self, owner: &DeviceOwner) -> Result<Proof, Refusal> {
        let began = std::time::Instant::now();
        let proof = stream_original(owner, &self.shape, &self.asked, &self.ids, &self.units, self.top, self.dest)?;
        mark_resident(owner, self.dest.key, self.mips, proof)?;
        let micros = began.elapsed().as_micros() as u64;
        // What converting it takes is noted for the next start. Compression
        // never runs while the game renders.
        let mut again = false;
        if crate::dstorage::on_demand::learn() && self.missing.unkeyed == 0
            && let Some(facts) = &self.missing.facts
        {
            // SAFETY: `asked` keeps each file until the end of this function.
            let paths = self.asked.reads.iter().map(|(_, file)| unsafe { &**file }.path());
            let _ = crate::dstorage::texture_store::convert_list::note(
                &self.desc, facts, self.top, self.asked.image as u64, &mut self.missing.missed, self.ids.iter().copied().zip(paths)
            );
            again = self.missing.missed.is_empty();
        }
        stream_stats(self.asked.image as u64, micros, again);
        Ok(proof)
    }
}

// Reuse scratch across requests on each streaming thread. Never expose the
// engine's placeholder staging addresses to ReadFile or to the decoder.
thread_local! {
    static COLD_IMAGE: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn stream_original(
    owner: &DeviceOwner,
    shape: &stream::StreamTexture,
    asked: &EngineReads,
    ids: &[crate::dstorage::texture_store::stored::ReadId],
    units: &Units,
    top: u32,
    dest: Dest,
) -> Result<Proof, Refusal> {
    use crate::dstorage::{texture_store::prewarm, title::wave};
    use enginehook_contract::proof::ProofCell;
    use enginehook_d3d12::{resource::HostResource, texture::stored::ChainSource};
    use std::num::NonZeroU64;
    // The image has the place of every mip, the reads fill only those of the units.
    let layout = stream::chain_layout(shape, top)?;
    let wanted: Vec<_> = units.units.iter()
        .map(|(unit, _)| crate::dstorage::texture_store::units::unit_bytes(&layout, shape.desc.mips, top, unit.first, unit.count))
        .collect();
    let size = prewarm::staging_len(ids, asked.image, &wanted)?;
    if asked.image == 0 || size > crate::dstorage::on_demand::MAX_IMAGE || ids.len() != asked.reads.len() {
        return Err(prewarm::SIZE);
    }
    COLD_IMAGE.with(|cell| {
        let mut buffer = cell.try_borrow_mut().map_err(|_| Refusal::new("on-demand-recursive-texture-read"))?;
        if size > buffer.len() {
            // Fresh zero pages: a small read in a large image touches only its own.
            *buffer = Vec::new();
            *buffer = vec![0; size];
        }
        let base = buffer.as_mut_ptr();
        let mut commands = Vec::with_capacity(ids.len());
        for ((read, file), id) in asked.reads.iter().zip(ids) {
            let mut read = *read;
            // staging_len checked all ranges for overflow, overlap and coverage.
            // The pointer stays valid until wave::run drains every outstanding task.
            read.destination = base.wrapping_add(id.staging_offset as usize);
            commands.push(com::Command::Read { read, file: *file });
        }
        // The capture owns the file references. The borrowed command array must
        // not release them a second time. All decode jobs use the existing pool.
        wave::run(&commands, &ProofCell::default()).map_err(|failure| failure.refusal)?;
        let source = ChainSource::new(&dest.plan, &buffer[..asked.image], top)?;
        let uploader = owner.book().backend().uploader();
        let mut proof = Proof::NONE;
        for (unit, _) in &units.units {
            let fence = owner.book().with_produced(dest.key, |host, _| {
                let HostResource::Texture(texture) = host else { return Err(SLOT_MISMATCH); };
                let value = source.upload_unseen(uploader, texture, dest.host_top, unit.first, unit.count)?;
                NonZeroU64::new(value).map(Some).ok_or(SLOT_MISMATCH)
            })??.ok_or(SLOT_MISMATCH)?;
            proof = proof.and(Proof::upload(fence.get()));
        }
        if buffer.capacity() > 8 << 20 { *buffer = Vec::new(); }
        Ok(proof)
    })
}

fn stream_stats(bytes: u64, elapsed: u64, again: bool) {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    static COUNT: AtomicU64 = AtomicU64::new(0);
    static MICROS: AtomicU64 = AtomicU64::new(0);
    static BYTES: AtomicU64 = AtomicU64::new(0);
    static MAX: AtomicU64 = AtomicU64::new(0);
    static AGAIN: AtomicU64 = AtomicU64::new(0);
    let again = AGAIN.fetch_add(u64::from(again), Relaxed) + u64::from(again);
    let count = COUNT.fetch_add(1, Relaxed) + 1;
    let total_us = MICROS.fetch_add(elapsed, Relaxed) + elapsed;
    let total_bytes = BYTES.fetch_add(bytes, Relaxed) + bytes;
    let peak_us = MAX.fetch_max(elapsed, Relaxed).max(elapsed);
    if count.is_power_of_two() || count.is_multiple_of(4096) {
        tracing::info!(count, again, total_us, total_bytes, peak_us, "cold texture uploads so far, by threads of their own (again: already read once in this run)");
    }
}

/// A stored load of whole-chain subresources into `dest`'s own: the stored
/// image is the copyable footprint of the range, the same in both chains
/// (a mip keeps its extent), so only the destination index moves.
pub(super) fn host_load(load: &enginehook_contract::plan::Load, dest: &Dest) -> Result<enginehook_contract::plan::Load, Refusal> {
    use enginehook_contract::plan::Dst;
    let Dst::Texture { first, count, top } = load.dst else { return Err(SLOT_MISMATCH) };
    let mips = u32::from(dest.plan.shape.mips);
    if dest.host_top != 0 && (mips == 0 || first % mips < dest.host_top || first % mips + count > mips) {
        return Err(SLOT_MISMATCH);
    }
    let first = enginehook_d3d12::texture::chain_subresource(&dest.plan, dest.host_top, first);
    Ok(enginehook_contract::plan::Load { dst: Dst::Texture { first, count, top }, ..*load })
}

/// Every stored load of an upgrade was issued: its mips hold content once
/// `proof` (theirs together) is reached.
pub(super) fn mark_resident(owner: &DeviceOwner, key: Key, mips: u32, proof: Proof) -> Result<(), Refusal> {
    use enginehook_d3d12::resource::HostResource;
    if proof.is_none() {
        return Err(SLOT_MISMATCH);
    }
    owner.book().with(key, |host, _| match host {
        HostResource::Texture(host) => {
            host.resident().mark(mips, proof);
            Ok(())
        }
        _ => Err(SLOT_MISMATCH),
    })?
}

/// How one upgrade is served: every unit a sealed hit (one load per unit,
/// the reads dropped unread), or not (play's stop, [`missing_stop`]).
pub(super) enum Served {
    Load(Vec<enginehook_contract::plan::Load>),
    Missing(Missing),
}

/// Why an upgrade has no stored load for every unit: the refusal, the
/// plan facts (`None`: a plan the conversion does not take) and the units
/// without an entry (keyed) or without a key.
pub(crate) struct Missing {
    pub(crate) refusal: Refusal,
    pub(crate) facts: Option<crate::dstorage::texture_store::convert_list::Facts>,
    pub(crate) missed: Vec<crate::dstorage::texture_store::convert_list::Unit>,
    pub(crate) unkeyed: usize,
}

/// An upgrade's units and keys ([`crate::dstorage::texture_store::units`]): `None` facts for a
/// plan the conversion does not take, `None` key for a unit without one
/// logical range: neither can be stored, so both stop by name.
pub(crate) struct Units {
    pub(crate) facts: Option<crate::dstorage::texture_store::convert_list::Facts>,
    pub(crate) units: Vec<(crate::dstorage::texture_store::units::UnitId, Option<enginehook_cache::Key>)>,
}

/// The units and keys of an upgrade of `shape` into a texture of `plan`
/// from the engine's captured reads `ids` and its submits (pure).
pub(crate) fn upgrade_units(
    shape: &stream::StreamTexture,
    read: stream::StreamRead,
    plan: &enginehook_contract::plan::TexturePlan,
    record: &stream::LayoutRecord,
    ids: &[crate::dstorage::texture_store::stored::ReadId],
    submits: &[crate::dstorage::texture_store::units::SubmitAt],
) -> Result<Units, Refusal> {
    use crate::dstorage::texture_store::units::{RequestAt, coarsest_mip, spans, unit_id, unit_key};
    let archive = ids.first().ok_or(crate::dstorage::texture_store::stored::NO_READS)?.archive;
    let one_archive = ids.iter().all(|r| r.archive == archive);
    let requests: Vec<RequestAt> = ids.iter().map(|r| RequestAt { staging: r.staging_offset, size: r.destination_size, codec: r.codec }).collect();
    let facts = crate::dstorage::texture_store::convert_list::Facts::of(plan);
    let mut units = Vec::new();
    for span in spans(shape, read.top, read.first_mip, read.last_mip, coarsest_mip(record)?)? {
        let id = unit_id(&span, read.top, archive, submits, &requests).filter(|_| one_archive);
        let key = match (&facts, &id) {
            (Some(facts), Some(id)) => Some(unit_key(&record.desc, facts, id)),
            _ => None,
        };
        let id = id.unwrap_or(crate::dstorage::texture_store::units::UnitId { first: span.first, count: span.count, top: read.top, archive, logical: 0, size: 0, codecs: 0 });
        units.push((id, key));
    }
    Ok(Units { facts, units })
}

pub(super) fn serve_units(owner: &DeviceOwner, units: &Units) -> Result<Served, Refusal> {
    let empty = crate::dstorage::texture_store::stored::empty();
    let mut loads = Vec::new();
    let mut missed = Vec::new();
    let mut unkeyed = 0;
    for &(id, key) in &units.units {
        let Some(key) = key else {
            unkeyed += 1;
            continue;
        };
        if empty {
            missed.push(crate::dstorage::texture_store::convert_list::Unit { id, key });
            continue;
        }
        match crate::dstorage::texture_store::stored::lookup(owner, key, id.first, id.count)? {
            crate::dstorage::texture_store::stored::Serve::Load(load) => loads.push(load),
            crate::dstorage::texture_store::stored::Serve::Miss => missed.push(crate::dstorage::texture_store::convert_list::Unit { id, key }),
        }
    }
    let refusal = missing_refusal(units.facts.is_some(), unkeyed, missed.len());
    Ok(match refusal {
        None => Served::Load(loads),
        Some(refusal) => Served::Missing(Missing { refusal, facts: units.facts, missed, unkeyed }),
    })
}

/// The stop of an upgrade (pure): none when every unit is stored; a plan the
/// conversion does not take, then a unit without a key, before a unit
/// without an entry.
pub(crate) fn missing_refusal(facts: bool, unkeyed: usize, missed: usize) -> Option<Refusal> {
    if !facts {
        Some(crate::dstorage::texture_store::stored::TEXTURE_PLAN)
    } else if unkeyed > 0 {
        Some(crate::dstorage::texture_store::stored::TEXTURE_UNKEYED)
    } else if missed > 0 {
        Some(crate::dstorage::texture_store::stored::TEXTURE_MISSING)
    } else {
        None
    }
}

/// Play's stop for an upgrade without a stored load for every unit, naming
/// the asset: archive (host path and identity), descriptor, mips, the first
/// missing unit. The keyed units that missed are listed first and the
/// conversion stamp marked stale, so the next boot converts them.
#[cold]
#[inline(never)]
pub(super) fn missing_stop<'a>(
    missing: &Missing,
    desc: &[u8; 14],
    read: stream::StreamRead,
    image: u64,
    ids: &[crate::dstorage::texture_store::stored::ReadId],
    paths: impl ExactSizeIterator<Item = &'a [u16]> + Clone,
) -> ! {
    let archive = paths.clone().next().map(|p| String::from_utf16_lossy(p.split(|&c| c == 0).next().unwrap_or(&[]))).unwrap_or_default();
    let mut listed = Ok(());
    if let Some(facts) = &missing.facts
        && !missing.missed.is_empty()
    {
        let mut units = missing.missed.clone();
        listed = crate::dstorage::texture_store::convert_list::note(desc, facts, read.top, image, &mut units, ids.iter().copied().zip(paths));
    }
    if let Some(assets) = crate::boot::assets() {
        crate::dstorage::texture_store::stamp::invalidate(&assets);
    }
    let unit = missing.missed.first().map(|u| u.id);
    let desc_hex = u128::from_le_bytes({
        let mut b = [0u8; 16];
        b[..14].copy_from_slice(desc);
        b
    });
    let desc_text = format!("{desc_hex:028x}");
    refuse(
        missing.refusal,
        &[
            ("archive", Value::Show(&archive)),
            ("archive_identity", Value::Hex(ids.first().map_or(0, |r| r.archive))),
            ("descriptor", Value::Show(&desc_text)),
            ("top_mip", Value::U(u64::from(read.top))),
            ("first_mip", Value::U(u64::from(read.first_mip))),
            ("last_mip", Value::U(u64::from(read.last_mip))),
            ("units_missing", Value::U(missing.missed.len() as u64)),
            ("units_unkeyed", Value::U(missing.unkeyed as u64)),
            ("unit_first", Value::U(unit.map_or(0, |u| u64::from(u.first)))),
            ("unit_count", Value::U(unit.map_or(0, |u| u64::from(u.count)))),
            ("unit_logical_offset", Value::Hex(unit.map_or(0, |u| u.logical))),
            ("unit_size", Value::U(unit.map_or(0, |u| u.size))),
            ("listed_for_conversion", Value::Bool(listed.is_ok() && !missing.missed.is_empty())),
        ],
    )
}

#[cfg(test)]
#[path = "tests/held.rs"]
mod tests_held;
