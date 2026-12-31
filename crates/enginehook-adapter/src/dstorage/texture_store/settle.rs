//! The `textures` store's side of [`crate::dstorage::settle`]: its units against the
//! `.ttpf` stores. A unit's key hashes the converter's version, so an entry found
//! under today's key is this version's; the sample proves that its bytes are too.

use std::cell::RefCell;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use enginehook_cache::blocks::decode_blocks;
use enginehook_cache::{AssetStore, CACHE_ENTRY_CORRUPT, CACHE_OLD_LAYOUT, Codec as _, GDEFLATE_UNAVAILABLE, GDeflate, Unnamed};
use enginehook_contract::progress::{Signal, note};
use enginehook_contract::refusal::Refusal;
use windows::Win32::Graphics::Direct3D12::ID3D12Device;

use super::convert_list::{Listed, Unit};
use super::prewarm::{self, ARCHIVE_CHANGED, ARCHIVE_MISSING, ARCHIVE_READ, CANCELLED, Context, Progress, WORK, Work};
use super::stamp::STORE_KIND;
use super::stored::{KIND_TEXTURE_MIPS, KIND_TEXTURE_MIPS_BLOCKS, adopt_earlier, identity};
use super::walk::{self, Walked};
use crate::dstorage::settle::{SAMPLE, Sample, Settled, end, gdeflate_of, spread};

const ANOTHER_KIND: &str = "an entry of a kind this version does not write";
const OTHER_BYTES: &str = "an entry that is not the texture of the game";

/// The most pages asked, spread over all of them. When none of so many has an
/// entry, less than one in a thousand of what the game needs is there.
const PAGES: usize = 4096;

/// Waits for a manifest another program holds ([`enginehook_cache::wait_readable`]):
/// before anything asks for the store.
pub fn wait_readable(cache_root: &Path) {
    enginehook_cache::wait_readable(cache_root, STORE_KIND, &identity());
}

/// Before the first open of the store: finds out whose its data is when nothing
/// says it. `missing`: the files of the game that are not there.
pub fn settle(device: &ID3D12Device, cache_root: &Path, title_dir: &Path, dll_dir: &Path, missing: &[String], cancel: &AtomicBool, progress: Progress) -> Result<Settled, Refusal> {
    adopt_earlier(cache_root)?;
    let Some(found) = Unnamed::find(cache_root, STORE_KIND, &identity())? else { return Ok(Settled::Known) };
    let sample = match AssetStore::open_unnamed(&found) {
        Ok(store) => sample(&store, device, title_dir, dll_dir, cancel, progress)?,
        Err(old) if old == CACHE_OLD_LAYOUT => Sample { other: Some(old.name()), ..Sample::default() },
        Err(refusal) => return Err(refusal),
    };
    end(found, &sample, missing)
}

fn sample(store: &AssetStore, device: &ID3D12Device, title_dir: &Path, dll_dir: &Path, cancel: &AtomicBool, progress: Progress) -> Result<Sample, Refusal> {
    let mut sample = Sample::default();
    let mut gdeflate = None;
    let ctx = Context::new(store, Some(device), title_dir);
    let mut stores = Vec::new();
    for path in walk::stores(title_dir)? {
        // One the walk does not know is refused by the conversion, by name.
        stores.extend(Walked::open(title_dir, &path).ok());
        note(Signal::Convert);
    }
    let pages: Vec<(usize, usize)> = stores.iter().enumerate().flat_map(|(s, w)| (0..w.store.pages.len()).map(move |p| (s, p))).collect();
    let asked = pages.len().min(PAGES) as u64;
    for (done, at) in in_steps(pages.len(), PAGES).enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(CANCELLED);
        }
        progress("checking the converted textures", 0, 1, done as u64, asked);
        let (s, p) = pages[at];
        let Ok((records, _)) = stores[s].records(p) else { continue };
        for listed in &records {
            let there: Vec<&Unit> = listed.units.iter().filter(|u| store.contains(u.key)).collect();
            if !there.is_empty() {
                compare(listed, &there, &ctx, dll_dir, &mut gdeflate, &mut sample)?;
            }
        }
        note(Signal::Convert);
        if sample.other.is_some() || sample.same >= SAMPLE {
            break;
        }
    }
    WORK.with(|work| *work.borrow_mut() = Work::default());
    Ok(sample)
}

/// [`spread`], so ordered that any beginning of it is spread too (pure): a sample is
/// full long before the last page, and a cut conversion fills the first ones.
fn in_steps(len: usize, most: usize) -> impl Iterator<Item = usize> {
    const STEPS: usize = 64;
    let places: Vec<usize> = spread(len, most).collect();
    let step = places.len().div_ceil(STEPS).max(1);
    (0..step).flat_map(move |from| places.iter().copied().skip(from).step_by(step).collect::<Vec<_>>())
}

/// Compares the units `there` of one record with what the conversion makes of it.
/// `gdeflate`: the codec of the units the card unpacks, loaded at the first one.
fn compare(listed: &Listed, there: &[&Unit], ctx: &Context<'_>, dll_dir: &Path, gdeflate: &mut Option<GDeflate>, sample: &mut Sample) -> Result<(), Refusal> {
    let ours = RefCell::new((Vec::new(), Vec::new()));
    let made = WORK.with_borrow_mut(|work| {
        prewarm::made(listed, there, work, ctx, &mut |unit, image| {
            let (stored, unpacked) = &mut *ours.borrow_mut();
            unpacked.clear();
            match ctx.cache.read_stored(unit.key, stored) {
                Ok(Some(place)) => {
                    let whole = match place.kind {
                        KIND_TEXTURE_MIPS => gdeflate_of(gdeflate, dll_dir)?.decompress_cpu(stored, place.raw_len as usize, unpacked),
                        KIND_TEXTURE_MIPS_BLOCKS => decode_blocks(stored, place.raw_len as usize, unpacked),
                        _ => {
                            sample.other = Some(ANOTHER_KIND);
                            return Ok(());
                        }
                    };
                    match whole {
                        Ok(()) if unpacked == image => sample.same += 1,
                        _ => sample.other = Some(OTHER_BYTES),
                    }
                }
                Ok(None) => {}
                Err(damaged) if damaged == CACHE_ENTRY_CORRUPT => sample.damaged += 1,
                Err(refusal) => return Err(refusal),
            }
            Ok(())
        })
    });
    match made {
        // The disk, or our own files: nothing is known of the store.
        Err(stop) if [ARCHIVE_READ, ARCHIVE_MISSING, ARCHIVE_CHANGED, GDEFLATE_UNAVAILABLE].contains(&stop) => Err(stop),
        Err(_) => {
            sample.unpacked_not += 1;
            Ok(())
        }
        Ok(()) => Ok(()),
    }
}

#[cfg(test)]
pub(super) mod tests;
