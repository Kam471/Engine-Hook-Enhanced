//! The trial of units stored in blocks before any store of the product holds one;
//! measuring build only.
//!
//! A second folder ([`DIR`]) beside `assets` holds, under the same keys, the
//! units an earlier flight loaded. [`make`] writes it from that flight's reload
//! trace (`enginehook blocks-trial`); a run whose trial names [`SWITCH`] opens it,
//! and [`taken`] turns a load to it. A unit it lacks comes from the store and is
//! counted: the flight counts only when these are few.

use std::collections::HashSet;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use enginehook_cache::blocks::{Blocks, Order, encode_kept};
use enginehook_cache::{AssetStore, Codec, Entry, Identity, Key};
use enginehook_contract::plan::{Load, StoredCodec};
use enginehook_contract::refusal::Refusal;
use enginehook_telemetry::reload::{self, Op};
use enginehook_telemetry::{count, counters};

use super::piece_store::pieces;
use super::road::Of;
use super::texture_store::walk::{self, Walked};
use super::texture_store::{stamp, stored};
use crate::device::DeviceOwner;

counters! {
    // Loads of side B whose unit the trial's folder lacks.
    pub BLOCKS_TRIAL_MISSING = "dstorage/blocks-trial-missing";
}

/// The switch: units up to a size in KiB come from the trial's folder.
pub const SWITCH: &str = "storage-blocks";
/// The folder, beside `assets`.
pub const DIR: &str = "blocks-trial";

/// The run turns [`SWITCH`] and its folder is missing or unfinished.
pub const NO_FOLDER: Refusal = Refusal::new("blocks-trial-no-folder");
/// The folder's entry is not the unit the load asks for.
pub const ENTRY: Refusal = Refusal::new("blocks-trial-entry");
/// The folder to write is not called [`DIR`], or is within the stores to read.
pub const NOT_OURS: Refusal = Refusal::new("blocks-trial-folder-name");
/// A slice of units left none of them in the folder.
pub const NOT_WRITTEN: Refusal = Refusal::new("blocks-trial-not-written");
/// The trace could not be read, or is of another layout.
pub const TRACE: Refusal = Refusal::new("blocks-trial-trace");

/// Unpacked bytes after which what was written is named for good: what a stop
/// at any moment can lose. More for the whole stores, whose table is long: it is
/// written [`SLICES`] times at most.
const SLICE: u64 = 1 << 30;
const SLICES: u64 = 40;
/// `DXGI_FORMAT_BC1_TYPELESS`, `_UNORM` and `_UNORM_SRGB`.
const BC1: RangeInclusive<u32> = 70..=72;

fn identity() -> Identity {
    Identity { image_hash: stored::CONTENT_KEYED.to_owned(), producer: "enginehook-blocks-trial".to_owned(), producer_version: "2".to_owned() }
}

/// A store of the trial: its folder, the kind of its units, and the kind that
/// they have in the product's store.
fn kinds(of: Of) -> (&'static str, u8, u8) {
    match of {
        Of::Textures => (stamp::STORE_KIND, stored::KIND_TEXTURE_MIPS_BLOCKS, stored::KIND_TEXTURE_MIPS),
        Of::World => (pieces::STORE_KIND, pieces::KIND_GPU_BLOCKS, pieces::KIND_GDEFLATE),
    }
}

struct Half {
    store: AssetStore,
    /// The storage file id of its data, opened once.
    file: Mutex<Option<u32>>,
}

/// By [`Of`].
static TRIAL: OnceLock<[Half; 2]> = OnceLock::new();

/// Opens the folder beside `assets` in a run whose trial names [`SWITCH`].
pub fn open(assets: &Path) -> Result<(), Refusal> {
    if !enginehook_telemetry::ab::names(SWITCH) {
        return Ok(());
    }
    let root = assets.with_file_name(DIR);
    let half = |of| {
        let kind = kinds(of).0;
        if !AssetStore::finished(&root, kind, &identity()) {
            tracing::error!(why = NO_FOLDER.name(), kind, "the trial's folder is missing or unfinished: make it with `enginehook blocks-trial`");
            return Err(NO_FOLDER);
        }
        Ok(Half { store: AssetStore::open_read(&root, kind, &identity())?, file: Mutex::new(None) })
    };
    TRIAL.set([half(Of::Textures)?, half(Of::World)?]).map_err(|_| stored::INSTALLED_TWICE)
}

/// Whether `raw_len` bytes are within a limit of `kib` (0: none is;
/// `ab::ALL`: every one).
fn within(raw_len: u32, kib: u32) -> bool {
    kib == enginehook_telemetry::ab::ALL || u64::from(raw_len) <= u64::from(kib) << 10
}

/// `load` of the unit `key`, from the trial's folder when the frame's side
/// takes units of its size there.
pub fn taken(load: Load, of: Of, key: Key, owner: &DeviceOwner) -> Result<Load, Refusal> {
    if !within(load.raw_len, enginehook_telemetry::ab_size!("storage-blocks")) {
        return Ok(load);
    }
    let half = &TRIAL.get().ok_or(NO_FOLDER)?[of as usize];
    let Some(place) = half.store.get(key) else {
        count!(BLOCKS_TRIAL_MISSING, u64::from(load.raw_len));
        return Ok(load);
    };
    if place.kind != kinds(of).1 || place.raw_len != load.raw_len {
        return Err(ENTRY);
    }
    let mut file = half.file.lock().unwrap_or_else(|p| p.into_inner());
    let file = match *file {
        Some(id) => id,
        None => *file.insert(owner.book().backend().storage().ok_or(stored::NOT_INSTALLED)?.open_file(&half.store.data_path())?),
    };
    Ok(Load { file, offset: place.offset, stored_len: place.stored_len, codec: StoredCodec::Blocks, ..load })
}

/// Units and bytes of a store of the trial.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Written {
    pub units: u64,
    pub raw: u64,
    pub gdeflate: u64,
    pub blocks: u64,
    /// Units this run wrote, and those of them in another order.
    pub now: u64,
    pub reordered: u64,
}

/// What [`make`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Made {
    /// Units the trace loaded, each once; none for the whole stores.
    pub asked: Option<usize>,
    /// Units of BC1 textures the game's stores name.
    pub bc1: usize,
    pub textures: Written,
    pub world: Written,
}

/// Offset in the data file, stored and unpacked length: a unit as a trace names it.
type Loaded = (u64, u32, u32);

/// The units a reload trace loaded from the stores: offset in the data file,
/// stored and unpacked length. The file is not told apart: two stores with a
/// unit at one offset and of the same two lengths give one unit too many. The
/// loads from a trial's folder are named by its own offsets: they are in the
/// answer, and nearly always no unit of the stores.
fn units(trace: &[u8]) -> Result<HashSet<Loaded>, Refusal> {
    let word = |b: &[u8], at: usize| u64::from_le_bytes(std::array::from_fn(|i| b[at * 8 + i]));
    let records = trace.get(reload::HEADER..).ok_or(TRACE)?;
    if trace[..8] != reload::MAGIC || word(trace, 2) != reload::BYTES as u64 {
        return Err(TRACE);
    }
    Ok(records
        .chunks_exact(reload::BYTES)
        .filter(|r| r[0] == Op::Load as u8)
        .map(|r| (word(r, 3) & ((1 << 48) - 1), word(r, 4) as u32, (word(r, 4) >> 32) as u32))
        .collect())
}

/// `work` on `threads` threads, each given its number; the first refusal.
fn on_threads(threads: usize, work: impl Fn(usize) -> Result<(), Refusal> + Sync) -> Result<(), Refusal> {
    let work = &work;
    std::thread::scope(|scope| {
        let all: Vec<_> = (0..threads).map(|at| scope.spawn(move || work(at))).collect();
        all.into_iter().map(|one| one.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))).collect()
    })
}

/// The units of the BC1 textures under the game's folder, as its `.ttpf` stores
/// say: a unit does not tell its format. A store or page the walk cannot read names
/// none, and its units keep their order.
fn bc1_units(game: &Path, threads: usize) -> Result<HashSet<Key>, Refusal> {
    let found = Mutex::new(HashSet::new());
    for store in walk::stores(game)?.iter().filter_map(|path| Walked::open(game, path).ok()) {
        let next = AtomicUsize::new(0);
        on_threads(threads, |_| {
            let mut keys = Vec::new();
            loop {
                let page = next.fetch_add(1, Ordering::Relaxed);
                if page >= store.store.pages.len() {
                    break;
                }
                let Ok((listed, _)) = store.records(page) else { continue };
                keys.extend(listed.iter().filter(|l| BC1.contains(&l.facts.format)).flat_map(|l| l.units.iter().map(|u| u.key)));
            }
            found.lock().unwrap_or_else(|p| p.into_inner()).extend(keys);
            Ok(())
        })?;
    }
    Ok(found.into_inner().unwrap_or_else(|p| p.into_inner()))
}

/// What [`make`] reads and writes.
pub struct Work<'a> {
    /// The reload trace whose units are wanted; without one, every unit.
    pub trace: Option<&'a Path>,
    /// The stores the flight loaded from; only read.
    pub assets: &'a Path,
    /// The game's folder; only read.
    pub game: &'a Path,
    /// The trial's folder ([`DIR`]).
    pub out: &'a Path,
    /// What unpacks the stores' units, one for each thread to use.
    pub gdeflate: &'a [Box<dyn Codec>],
}

/// Writes the units that the flight of the trace loaded, or all, in blocks into the
/// folder `out`. A run goes on where an earlier one was stopped, at most a slice
/// ([`SLICE`]) behind it, and adds to the folder of another trace.
pub fn make(work: &Work<'_>, progress: &dyn Fn(&str, usize, usize)) -> Result<Made, Refusal> {
    if work.out.file_name() != Some(DIR.as_ref()) || work.out.starts_with(work.assets) {
        return Err(NOT_OURS);
    }
    let asked = work.trace.map(|trace| units(&std::fs::read(trace).map_err(|_| TRACE)?)).transpose()?;
    let bc1 = bc1_units(work.game, work.gdeflate.len())?;
    let world = enginehook_cache::kind_dir(work.assets, pieces::STORE_KIND, &pieces::identity())?;
    let write = |of, from: PathBuf| convert(asked.as_ref(), &bc1, &AssetStore::open_inspect(&from)?, of, work, progress);
    Ok(Made { textures: write(Of::Textures, stamp::store_dir(work.assets)?)?, world: write(Of::World, world)?, asked: asked.as_ref().map(HashSet::len), bc1: bc1.len() })
}

fn convert(asked: Option<&HashSet<Loaded>>, bc1: &HashSet<Key>, from: &AssetStore, of: Of, work: &Work<'_>, progress: &dyn Fn(&str, usize, usize)) -> Result<Written, Refusal> {
    let (name, kind, old) = kinds(of);
    let order = |key: Key| match of {
        Of::World => Order::Bytes16,
        Of::Textures if bc1.contains(&key) => Order::Halves8,
        Of::Textures => Order::Plain,
    };
    let wanted = |e: &Entry| e.kind == old && asked.is_none_or(|asked| asked.contains(&(e.offset, e.stored_len, e.raw_len)));
    let mut found: Vec<_> = from.entries()?.filter(|(_, e)| wanted(e)).collect();
    found.sort_unstable_by_key(|(_, e)| e.offset);
    let raw_all: u64 = found.iter().map(|(_, e)| u64::from(e.raw_len)).sum();
    let limit = SLICE.max(raw_all / SLICES);
    let (now, reordered) = (AtomicU64::new(0), AtomicU64::new(0));
    let mut before = usize::MAX;
    loop {
        // Closed at the end of every slice, which names what it wrote for good.
        let to = AssetStore::open_write(work.out, name, &identity())?;
        let left: Vec<_> = found.iter().filter(|(key, _)| !to.contains(*key)).collect();
        progress(name, found.len() - left.len(), found.len());
        if left.is_empty() {
            let mut done = Written { units: found.len() as u64, raw: raw_all, now: now.into_inner(), reordered: reordered.into_inner(), ..Written::default() };
            for (key, entry) in &found {
                done.gdeflate += u64::from(entry.stored_len);
                done.blocks += to.get(*key).map_or(0, |place| u64::from(place.stored_len));
            }
            to.finish()?;
            return Ok(done);
        }
        if left.len() >= before {
            return Err(NOT_WRITTEN);
        }
        before = left.len();
        let mut bytes = 0;
        let within = |(_, e): &&&(Key, Entry)| {
            let more = bytes < limit;
            bytes += u64::from(e.raw_len);
            more
        };
        let slice = left.iter().take_while(within).count();
        let next = AtomicUsize::new(0);
        on_threads(work.gdeflate.len(), |at| {
            let (mut stored, mut raw, mut back) = (Vec::new(), Vec::new(), Vec::new());
            while let Some(&&(key, entry)) = left[..slice].get(next.fetch_add(1, Ordering::Relaxed)) {
                // Checks the stored bytes' checksum, which the decoder relies on.
                from.read_stored(key, &mut stored)?.ok_or(ENTRY)?;
                raw.clear();
                work.gdeflate[at].decompress_cpu(&stored, entry.raw_len as usize, &mut raw)?;
                let unit = encode_kept(&raw, order(key), &mut back)?;
                now.fetch_add(1, Ordering::Relaxed);
                reordered.fetch_add(u64::from(Blocks::of(&unit)?.order() != Order::Plain), Ordering::Relaxed);
                to.put_wait(key, kind, entry.raw_len, unit)?;
            }
            Ok(())
        })?;
    }
}

#[cfg(test)]
mod tests;
