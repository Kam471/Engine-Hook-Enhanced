//! The `world` store's side of [`crate::dstorage::settle`]: its entries against the
//! archives. Each kind of entry is a sample of its own, since a version may change
//! one kind alone: between the first two, class B went from a marker to GDeflate
//! while every key stayed the same.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use enginehook_cache::{AssetStore, CACHE_ENTRY_CORRUPT, CACHE_OLD_LAYOUT, Codec as _, GDeflate, Place, Unnamed};
use enginehook_contract::progress::{Signal, note};
use enginehook_contract::refusal::Refusal;
use enginehook_formats::rpf9::cipher::KeyMaterial;
use enginehook_formats::rpf9::walk::{self, Census, Located};
use libdeflater::Decompressor;

use super::convert::{ARCHIVE_IO, Archive, CANCELLED, Progress, adopt_earlier, archives, piece_key, read_exact_at};
use super::facts::{self, facts_only};
use enginehook_cache::blocks::decode_blocks;
use enginehook_cache::lz4;
use super::pieces::{KIND_FACTS, KIND_GDEFLATE, KIND_GPU_BLOCKS, KIND_LZ4, KIND_RAW, STORE_KIND, facts_key, identity};
use crate::dstorage::settle::{SAMPLE, Sample, Settled, end, gdeflate_of, spread};
use crate::dstorage::title::decode_pool::{INFLATE_FAILED, INFLATE_SIZE};
use crate::streamed_chunks::gpu::FileTypes;

const ANOTHER_KIND: &str = "an entry of a kind this version does not write";
const OTHER_BYTES: &str = "an entry that is not the piece of the archive";
const OTHER_FACTS: &str = "an entry of facts that is not of the archive's resources";

/// Waits for a manifest another program holds ([`enginehook_cache::wait_readable`]):
/// before anything asks for the store.
pub fn wait_readable(cache_root: &Path) {
    enginehook_cache::wait_readable(cache_root, STORE_KIND, &identity());
}

/// Before the first open of the store: finds out whose its data is when nothing
/// says it. `image`, `image_hash` and `dll_dir` as in [`super::convert`];
/// `missing`: the files of the game that are not there.
#[allow(clippy::too_many_arguments)]
pub fn settle(cache_root: &Path, title_dir: &Path, image: &[u8], image_hash: &str, dll_dir: &Path, missing: &[String], cancel: &AtomicBool, progress: Progress) -> Result<Settled, Refusal> {
    adopt_earlier(cache_root)?;
    let Some(found) = Unnamed::find(cache_root, STORE_KIND, &identity())? else { return Ok(Settled::Known) };
    let keys = super::rpf9_keys::material(image, image_hash)?;
    let types = crate::streamed_chunks::store_file_types()?;
    let archives = archives(title_dir)?;
    let read = |archive: &Archive, each: &mut dyn FnMut(Located)| located(archive, &keys, each);
    let sample = match AssetStore::open_unnamed(&found) {
        Ok(store) => sample(&store, &archives, &types, &read, dll_dir, cancel, progress)?,
        Err(old) if old == CACHE_OLD_LAYOUT => Sample { other: Some(old.name()), ..Sample::default() },
        Err(refusal) => return Err(refusal),
    };
    end(found, &sample, missing)
}

/// Every piece of `archive`, in the order of its index.
fn located(archive: &Archive, keys: &KeyMaterial, each: &mut dyn FnMut(Located)) -> Result<(), Refusal> {
    let file = std::fs::File::open(&archive.path).map_err(|_| ARCHIVE_IO)?;
    let size = file.metadata().map_err(|_| ARCHIVE_IO)?.len();
    let mut read = |at: u64, buf: &mut [u8]| {
        note(Signal::Convert);
        read_exact_at(&file, at, buf).map_err(|_| walk::READ)
    };
    walk::walk(&mut read, keys, size, 0, 0, &mut Census::default(), each).map_err(|e| Refusal::new(e.0))
}

/// Lists the pieces of an archive.
type Index<'a> = &'a dyn Fn(&Archive, &mut dyn FnMut(Located)) -> Result<(), Refusal>;

/// Compares a sample of the `store` with the `archives`, whose pieces `index` lists.
fn sample(store: &AssetStore, archives: &[Archive], types: &FileTypes, index: Index<'_>, dll_dir: &Path, cancel: &AtomicBool, progress: Progress) -> Result<Sample, Refusal> {
    let mut sample = Sample::default();
    // The pieces the store has an entry of: raw, LZ4, GDeflate, blocks.
    let mut stored: [Vec<(usize, Located)>; 4] = Default::default();
    let mut compare = Compare { store, dll_dir, inflater: Decompressor::new(), gdeflate: None };
    // About as many resources of facts as pieces of a kind, over all archives.
    let of_each = SAMPLE.div_ceil(archives.len().max(1));
    for (at, archive) in archives.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(CANCELLED);
        }
        progress(&archive.relative, at, archives.len(), 0, 0);
        let mut packed = Vec::new();
        index(archive, &mut |l| {
            if facts_only(&l, types) {
                facts::group(&mut packed, l);
            }
            match store.get(piece_key(archive.identity, &l)).map(|entry| entry.kind) {
                Some(KIND_RAW) => stored[0].push((at, l)),
                Some(KIND_LZ4) => stored[1].push((at, l)),
                Some(KIND_GDEFLATE) => stored[2].push((at, l)),
                Some(KIND_GPU_BLOCKS) => stored[3].push((at, l)),
                Some(_) => sample.other = Some(ANOTHER_KIND),
                None => {}
            }
        })?;
        if store.contains(facts_key(archive.identity)) {
            compare.facts(archive, &packed, of_each, &mut sample)?;
        }
        if sample.other.is_some() {
            return Ok(sample);
        }
    }
    let picked = stored.iter().flat_map(|of_kind| spread(of_kind.len(), SAMPLE).map(|i| of_kind[i]));
    let mut open: Option<(usize, std::fs::File)> = None;
    for (at, l) in picked {
        if cancel.load(Ordering::Relaxed) {
            return Err(CANCELLED);
        }
        if open.as_ref().is_none_or(|(have, _)| *have != at) {
            open = Some((at, std::fs::File::open(&archives[at].path).map_err(|_| ARCHIVE_IO)?));
        }
        if let Some((_, file)) = &open {
            compare.piece(&archives[at], file, &l, &mut sample)?;
        }
        note(Signal::Convert);
        if sample.other.is_some() {
            break;
        }
    }
    Ok(sample)
}

struct Compare<'a> {
    store: &'a AssetStore,
    dll_dir: &'a Path,
    inflater: Decompressor,
    gdeflate: Option<GDeflate>,
}

/// `unpacked` of the game's files; `None`, counted: it does not unpack.
fn of_the_game<T>(unpacked: Result<T, Refusal>, sample: &mut Sample) -> Result<Option<T>, Refusal> {
    match unpacked {
        Ok(it) => Ok(Some(it)),
        Err(damaged) if [INFLATE_FAILED, INFLATE_SIZE].contains(&damaged) => {
            sample.unpacked_not += 1;
            Ok(None)
        }
        Err(refusal) => Err(refusal),
    }
}

impl Compare<'_> {
    fn piece(&mut self, archive: &Archive, file: &std::fs::File, l: &Located, sample: &mut Sample) -> Result<(), Refusal> {
        let Some(original) = of_the_game(facts::inflated(file, l, &mut self.inflater), sample)? else { return Ok(()) };
        let mut entry = Vec::new();
        match self.store.read_stored(piece_key(archive.identity, l), &mut entry) {
            Ok(Some(place)) => match self.unpacked(place, &entry)? {
                Some(ours) if ours == original => sample.same += 1,
                _ => sample.other = Some(OTHER_BYTES),
            },
            Err(damaged) if damaged == CACHE_ENTRY_CORRUPT => sample.damaged += 1,
            Err(refusal) => return Err(refusal),
            Ok(None) => {}
        }
        Ok(())
    }

    /// The bytes of an entry that passed its checksum; `None`: it is not of the
    /// codec its kind says.
    fn unpacked(&mut self, place: Place, entry: &[u8]) -> Result<Option<Vec<u8>>, Refusal> {
        let mut out = Vec::new();
        let unpacked = match place.kind {
            KIND_RAW => return Ok(Some(entry.to_vec())),
            KIND_LZ4 => {
                out.resize(place.raw_len as usize, 0);
                lz4::decode_exact(entry, &mut out).is_ok()
            }
            KIND_GPU_BLOCKS => decode_blocks(entry, place.raw_len as usize, &mut out).is_ok(),
            _ => gdeflate_of(&mut self.gdeflate, self.dll_dir)?.decompress_cpu(entry, place.raw_len as usize, &mut out).is_ok(),
        };
        Ok(unpacked.then_some(out))
    }

    /// The entry of facts of `archive`: it names the resources `packed` the walk
    /// found, and what it says of `most` of them is what they say.
    fn facts(&mut self, archive: &Archive, packed: &[Vec<Located>], most: usize, sample: &mut Sample) -> Result<(), Refusal> {
        let mut entry = Vec::new();
        let kind = match self.store.read_stored(facts_key(archive.identity), &mut entry) {
            Err(damaged) if damaged == CACHE_ENTRY_CORRUPT => {
                sample.damaged += 1;
                return Ok(());
            }
            read => read?.map(|place| place.kind),
        };
        let table = facts::table_of(&entry, packed).filter(|_| kind == Some(KIND_FACTS));
        let Some(table) = table else {
            sample.other = Some(OTHER_FACTS);
            return Ok(());
        };
        let file = std::fs::File::open(&archive.path).map_err(|_| ARCHIVE_IO)?;
        for at in spread(packed.len(), most) {
            let Some(original) = of_the_game(facts::resource(&file, &packed[at], &mut self.inflater), sample)? else { continue };
            note(Signal::Convert);
            if !facts::says(&table, &original) {
                sample.other = Some(OTHER_FACTS);
                return Ok(());
            }
            sample.same += 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
