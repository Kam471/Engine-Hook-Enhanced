//! Writes the rests ([`super`]) of the game's files that are about to be deleted, after
//! their conversion.
//!
//! - **What there is to do** ([`pending`]) is known from the size and time of each
//!   original and the heads of its two copies alone.
//! - **At every start** a copy that is damaged or missing is made again for the files
//!   that are gone ([`mend`]).
//! - **Resumed**: each rest is complete for itself, so a stopped pass goes on with the
//!   next original. A copy that is damaged or missing is made from the other one when
//!   that is whole, else from the original.
//! - Only the indexes and what is kept are read, but two places less than [`JOIN`]
//!   apart are read in one go: on a hard disk a jump costs as much.
//! - A rest whose original is not there any more is never touched.

use std::fs::File;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use enginehook_contract::durable;
use enginehook_contract::refusal::Refusal;
use enginehook_formats::rpf9::toc::CODEC_ZLIB;
use enginehook_formats::rpf9::walk::{self, Census, Part};

use super::{DAMAGED, Head, IO, Original, Rest, UNIT, gone, head, range, read_at, word};
use crate::dstorage::originals;
use crate::dstorage::piece_store::rpf9_keys;
use crate::dstorage::texture_store::ttpf;

/// A range the table cannot say.
pub const SHAPE: Refusal = Refusal::new("original-rest-shape");
/// The original changed while its rest was made.
pub const CHANGED: Refusal = Refusal::new("original-rest-file-changed");
pub const WRITE: Refusal = Refusal::new("original-rest-write");
pub const CANCELLED: Refusal = Refusal::new("original-rest-cancelled");

/// The title's reads of plain files begin and end at multiples of this.
const PAGE: u64 = 4096;
/// An archive smaller than this is not worth a rest: the file itself stays.
const SMALL: u64 = 16 << 20;
/// Nor is one of which more than this part would be kept, or this many bytes.
const PART: u64 = 16;
const MOST: u64 = 1 << 30;
/// Places closer than this are read in one go, up to [`READ`] bytes.
const JOIN: u64 = 1 << 20;
const READ: u64 = 4 << 20;

/// Shows the original at work, its place among all, and the MiB kept of it.
pub type Progress<'a> = &'a (dyn Fn(&str, usize, usize, u64, u64) + Sync);
/// Lists the parts of an archive.
pub(super) type Index<'a> = &'a dyn Fn(&File, u64, &mut dyn FnMut(Part)) -> Result<(), Refusal>;

/// What a pass wrote.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Made {
    pub rests: usize,
    /// Originals the title needs themselves.
    pub whole: usize,
    /// Bytes of one copy of each rest.
    pub bytes: u64,
}

/// The game's files whose rest is not there in two copies.
pub fn pending(assets: &Path, title_dir: &Path) -> Result<Vec<Original>, Refusal> {
    let mut out = Vec::new();
    for ext in ["rpf", "ttpf"] {
        for path in originals::files(title_dir, ext)? {
            let original = Original::of(title_dir, &path)?;
            let right = |copy: &Path| matches!(head(copy), Ok(Some(head)) if head.original == original);
            if !original.copies(assets).iter().all(|copy| right(copy)) {
                out.push(original);
            }
        }
    }
    Ok(out)
}

/// Writes what is missing of the rests of `originals`. `image` and `image_hash`: the
/// title's image, which has the keys of the archives; it is asked for with the first one.
#[allow(clippy::too_many_arguments)]
pub fn make(assets: &Path, title_dir: &Path, originals: &[Original], image: &dyn Fn() -> Result<Vec<u8>, Refusal>, image_hash: &str, threads: usize, cancel: &AtomicBool, progress: Progress) -> Result<Made, Refusal> {
    let keys = std::cell::OnceCell::new();
    let index = |file: &File, size: u64, each: &mut dyn FnMut(Part)| {
        let keys = match keys.get() {
            Some(keys) => keys,
            None => {
                let made = rpf9_keys::material(&image()?, image_hash)?;
                keys.get_or_init(|| made)
            }
        };
        let mut read = |at: u64, buf: &mut [u8]| read_at(file, at, buf).map_err(|_| walk::READ);
        walk::parts(&mut read, keys, size, (0, size), 0, &mut Census::default(), each).map_err(|e| Refusal::new(e.0))
    };
    make_with(assets, title_dir, originals, &index, threads, cancel, progress)
}

pub(super) fn make_with(assets: &Path, title_dir: &Path, originals: &[Original], index: Index<'_>, threads: usize, cancel: &AtomicBool, progress: Progress) -> Result<Made, Refusal> {
    let mut made = Made::default();
    for (at, original) in originals.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(CANCELLED);
        }
        let told = |done: u64, total: u64| progress(&original.relative, at, originals.len(), done >> 20, total >> 20);
        told(0, 0);
        let head = match mended(assets, original)? {
            Some(head) => head,
            None => {
                let (head, body) = of(title_dir, original, index, threads, cancel, &told)?;
                for copy in original.copies(assets) {
                    save(&copy, &[&head.bytes(), &body[0], &body[1]])?;
                }
                gone::forget(assets, original)?;
                head
            }
        };
        if head.whole { made.whole += 1 } else { made.rests += 1 }
        made.bytes += head.ends().map_or(0, |(_, end)| end);
    }
    Ok(made)
}

/// `rest` was opened for `original`, which is gone: when its other copy is not there or
/// not whole, it is made again. A failure is told: one copy is enough to play.
pub(in crate::dstorage) fn mend(assets: &Path, original: &Original, rest: &Rest) {
    let [first, second] = original.copies(assets);
    let right = |copy: &Path| matches!(head(copy), Ok(Some(head)) if head.original == *original);
    if (rest.path != first || !right(&second))
        && let Err(refusal) = mended(assets, original)
    {
        tracing::warn!(refusal = refusal.name(), file = original.relative, "one of the two copies of what was kept of a file that was taken out is damaged and could not be made again");
    }
}

/// Makes the copy that is not right from the other one, if that is whole.
fn mended(assets: &Path, original: &Original) -> Result<Option<Head>, Refusal> {
    let copies = original.copies(assets);
    for (good, other) in [(&copies[0], &copies[1]), (&copies[1], &copies[0])] {
        if let Ok(Some(head)) = head(good)
            && head.original == *original
            && let Ok(rest) = Rest::open(good)
        {
            save(other, &[&std::fs::read(good).map_err(|_| IO)?])?;
            return Ok(Some(rest.head));
        }
    }
    Ok(None)
}

fn save(path: &Path, parts: &[&[u8]]) -> Result<(), Refusal> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| durable::replace(Path::new(&tmp), path, parts)).map_err(|_| WRITE)
}

/// The head of the rest of `original`, its table and its bytes.
fn of(title_dir: &Path, original: &Original, index: Index<'_>, threads: usize, cancel: &AtomicBool, told: &(dyn Fn(u64, u64) + Sync)) -> Result<(Head, [Vec<u8>; 2]), Refusal> {
    let path = title_dir.join(&original.relative);
    let file = File::open(&path).map_err(|_| IO)?;
    let archive = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("rpf"));
    let ranges = if archive { of_archive(&file, original.size, index)? } else { Some(merged(of_textures(&path)?, original.size)) };
    let whole = ranges.is_none();
    let words = ranges.unwrap_or_default().into_iter().map(word).collect::<Result<Vec<u64>, Refusal>>()?;
    let kept = copied(&file, &words, original.size, threads, cancel, told)?;
    if Original::of(title_dir, &path)? != *original {
        return Err(CHANGED);
    }
    let table: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let body = blake3::Hasher::new().update(&table).update(&kept).finalize();
    Ok((Head { original: original.clone(), whole, ranges: words.len() as u64, kept: kept.len() as u64, body: *body.as_bytes() }, [table, kept]))
}

/// What is kept of an archive; `None`: the archive itself is needed.
fn of_archive(file: &File, size: u64, index: Index<'_>) -> Result<Option<Vec<(u64, u64)>>, Refusal> {
    if size < SMALL {
        return Ok(None);
    }
    let mut ranges = Vec::new();
    index(file, size, &mut |part| match part {
        // The title reads the header slots by themselves, through DirectStorage.
        Part::Head(at) => ranges.push((at, at + 16)),
        Part::Plain { offset, bytes } => ranges.push(in_pages(offset, bytes)),
        Part::Piece(l) if l.piece.codec != CODEC_ZLIB => ranges.push(in_pages(l.offset, u64::from(l.piece.source))),
        Part::Piece(_) => {}
    })?;
    let ranges = merged(ranges, size);
    let kept: u64 = ranges.iter().map(|(from, to)| to - from).sum();
    Ok((kept <= (size / PART).min(MOST)).then_some(ranges))
}

/// What is kept of a texture file: its node table, then the header, the pairs (16
/// bytes) and the keys (8) of its pages.
fn of_textures(path: &Path) -> Result<Vec<(u64, u64)>, Refusal> {
    let store = ttpf::Store::open(path)?;
    let mut ranges = vec![in_pages(0, 0x10 + 8 * store.nodes.len() as u64 + 0x10)];
    let table = store.split(0, 16 + 24 * store.pages.len() as u64)?;
    ranges.extend(table.iter().map(|c| in_pages(c.physical, u64::from(c.source_size))));
    Ok(ranges)
}

/// The pages that hold `bytes` bytes at `offset`; none for no bytes.
fn in_pages(offset: u64, bytes: u64) -> (u64, u64) {
    if bytes == 0 { (offset, offset) } else { (offset / PAGE * PAGE, (offset + bytes).next_multiple_of(PAGE)) }
}

/// `ranges` of an original of `size` bytes in order and in whole units, those that
/// touch as one (pure).
pub(super) fn merged(mut ranges: Vec<(u64, u64)>, size: u64) -> Vec<(u64, u64)> {
    ranges.retain(|r| r.0 < r.1);
    ranges.sort_unstable();
    let mut out: Vec<(u64, u64)> = Vec::new();
    for (from, to) in ranges {
        let (from, to) = (from / UNIT * UNIT, to.next_multiple_of(UNIT).min(size));
        match out.last_mut() {
            Some(last) if from <= last.1 => last.1 = last.1.max(to),
            _ if from < to => out.push((from, to)),
            _ => {}
        }
    }
    out
}

/// One read of the original: the ranges in it and where their bytes go, in order.
struct Read<'a> {
    ranges: Vec<(u64, u64)>,
    out: &'a mut [u8],
}

/// The bytes of the ranges `words` of an original of `size` bytes, one after the other.
fn copied(file: &File, words: &[u64], size: u64, threads: usize, cancel: &AtomicBool, told: &(dyn Fn(u64, u64) + Sync)) -> Result<Vec<u8>, Refusal> {
    let total: u64 = words.iter().map(|&w| range(w, size)).map(|(from, to)| to - from).sum();
    let mut kept = vec![0; total as usize];
    let mut left = &mut kept[..];
    let mut reads = Vec::new();
    for ranges in in_reads(words.iter().map(|&w| range(w, size))) {
        let bytes: u64 = ranges.iter().map(|(from, to)| to - from).sum();
        let (out, rest) = std::mem::take(&mut left).split_at_mut(bytes as usize);
        left = rest;
        reads.push(Read { ranges, out });
    }
    let reads = Mutex::new(reads.into_iter());
    let done = AtomicU64::new(0);
    let failed = Mutex::new(None);
    let work = || {
        enginehook_d3d12::workers::below_normal();
        let mut buffer = Vec::new();
        loop {
            // The lock is not held while it reads.
            let next = reads.lock().unwrap_or_else(PoisonError::into_inner).next();
            let Some(Read { ranges, out }) = next else { return };
            if cancel.load(Ordering::Relaxed) || failed.lock().is_ok_and(|f| f.is_some()) {
                return;
            }
            let bytes = out.len() as u64;
            if let Err(r) = one(file, &ranges, &mut buffer, out)
                && let Ok(mut f) = failed.lock()
            {
                f.get_or_insert(r);
            }
            told(done.fetch_add(bytes, Ordering::Relaxed) + bytes, total);
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            scope.spawn(work);
        }
    });
    if cancel.load(Ordering::Relaxed) {
        return Err(CANCELLED);
    }
    match failed.into_inner().ok().flatten() {
        // The file ends before what its index says.
        Some(short) if short == DAMAGED => Err(CHANGED),
        Some(refusal) => Err(refusal),
        None => Ok(kept),
    }
}

/// `ranges` as the reads that get them (pure): a long range is cut, near ones are joined.
pub(super) fn in_reads(ranges: impl Iterator<Item = (u64, u64)>) -> Vec<Vec<(u64, u64)>> {
    let mut out: Vec<Vec<(u64, u64)>> = Vec::new();
    for (from, to) in ranges {
        for from in (from..to).step_by(READ as usize) {
            let to = to.min(from + READ);
            match out.last_mut() {
                Some(read) if read.last().is_some_and(|last| from - last.1 < JOIN) && to - read[0].0 <= READ => read.push((from, to)),
                _ => out.push(vec![(from, to)]),
            }
        }
    }
    out
}

/// Reads `ranges` in one go into `out`; `buffer` is this thread's own.
fn one(file: &File, ranges: &[(u64, u64)], buffer: &mut Vec<u8>, mut out: &mut [u8]) -> Result<(), Refusal> {
    let (Some(first), Some(last)) = (ranges.first(), ranges.last()) else { return Ok(()) };
    if ranges.len() == 1 {
        return read_at(file, first.0, out);
    }
    buffer.resize((last.1 - first.0) as usize, 0);
    read_at(file, first.0, buffer)?;
    for (from, to) in ranges {
        let (now, rest) = std::mem::take(&mut out).split_at_mut((to - from) as usize);
        now.copy_from_slice(&buffer[(from - first.0) as usize..(to - first.0) as usize]);
        out = rest;
    }
    Ok(())
}
