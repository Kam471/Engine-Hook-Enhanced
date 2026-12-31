//! The rest of an original: the bytes of one of the game's files that no converted
//! store has, kept as they are beside the stores (`assets/game/<path in the
//! game>.rest`). The conversions read the index of a file from it that was taken out on
//! purpose ([`gone`]), and the title opens and reads such a file through it
//! ([`super::taken_out`]).
//!
//! - **Of an `.rpf`**: its indexes, those of the archives in it, the header slots of
//!   its resources, the pieces that lie unpacked, the encrypted entries, the files
//!   without a range table and what follows the last entry. Every packed piece is the
//!   `world` store's, whatever form that keeps it in: this file depends on neither the
//!   converter's version nor its codecs.
//! - **Of a `.ttpf`**: its node table and the pages of its texture table.
//! - Not kept, so refused by [`Rest::read`]: the packed content, and the space that
//!   aligns the entries of an archive, which no index names.
//! - The title reads plain files in whole pages of 4096 bytes, so what it reads that
//!   way is kept in whole pages ([`make`]).
//! - An original of which most would be kept has a head alone
//!   ([`Head::whole`]): the title needs the file itself.
//!
//! Two copies, `.rest` and `.rest.copy`: a few damaged bytes would otherwise ask for
//! an original of tens of GB. They are made of the files that the player wants to delete,
//! right before that ([`make`]), and of no other: a player who deletes nothing has none.
//! Little-endian; the head with the path of the original,
//! then the table of the ranges, then their bytes.

use std::fs::File;
use std::os::windows::fs::FileExt as _;
use std::path::{Path, PathBuf};

use enginehook_contract::progress::{DiskWork, Signal, note};
use enginehook_contract::refusal::Refusal;

use super::texture_store::{stored, walk};

pub mod gone;
pub mod make;

/// A copy that is not whole.
pub const DAMAGED: Refusal = Refusal::new("original-rest-damaged");
pub const IO: Refusal = Refusal::new("original-rest-io");
/// A read of bytes of an original that were not kept.
pub const NOT_KEPT: Refusal = Refusal::new("original-read-not-kept");

/// With the version of this layout and of what is kept.
const MAGIC: [u8; 8] = *b"EHREST\0\x01";
/// The head without the path that follows it.
const HEAD: usize = 128;
/// Where the head's own checksum is: over what is before it, and the path.
const HEAD_SUM: usize = 96;
/// The longest path, in bytes: a file name's limit of Windows, in UTF-8.
const PATH: usize = 3 * 32_768;
/// Ranges begin and end at multiples of this, but at the original's end.
const UNIT: u64 = 16;
/// Bits of a table word that hold the range's units; its first unit is above.
const LENGTH: u32 = 28;

/// One of the game's files as it was when its rest was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Original {
    /// Its path under the game's folder, `\` separators.
    pub relative: String,
    /// Its identity in the stores ([`stored::file_identity_under`]).
    pub identity: u64,
    pub size: u64,
    pub written: u64,
}

impl Original {
    /// The file `path` of the game in `title_dir`.
    pub fn of(title_dir: &Path, path: &Path) -> Result<Original, Refusal> {
        use std::os::windows::ffi::OsStrExt;
        let relative = walk::relative(title_dir, path).ok_or(IO)?;
        let (size, written) = stored::file_stamp(&path.as_os_str().encode_wide().collect::<Vec<_>>());
        Ok(Original { identity: stored::archive_identity(&relative, size, written), relative: String::from_utf16(&relative).map_err(|_| IO)?, size, written })
    }

    /// The two copies of its rest in the folder of the converted files.
    pub fn copies(&self, assets: &Path) -> [PathBuf; 2] {
        [".rest", ".rest.copy"].map(|end| assets.join(enginehook_host::layout::RESTS).join(format!("{}{end}", self.relative)))
    }

    /// Its rest: the first copy that is whole and its own.
    pub fn rest(&self, assets: &Path) -> Result<Rest, Refusal> {
        let rest = |copy: &PathBuf| Rest::open(copy).ok().filter(|rest| rest.head.original == *self);
        self.copies(assets).iter().find_map(rest).ok_or(DAMAGED)
    }
}

/// What the head of a rest says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    pub original: Original,
    /// The title needs the original itself: nothing is kept.
    pub whole: bool,
    ranges: u64,
    /// Bytes kept.
    pub kept: u64,
    /// Checksum of the table and the bytes kept.
    body: [u8; 32],
}

impl Head {
    fn bytes(&self) -> Vec<u8> {
        let path = self.original.relative.as_bytes();
        let mut out = MAGIC.to_vec();
        for word in [self.original.size, self.original.written, self.original.identity, self.ranges, self.kept, path.len() as u64, u64::from(self.whole)] {
            out.extend(word.to_le_bytes());
        }
        out.extend(self.body);
        let sum = blake3::Hasher::new().update(&out).update(path).finalize();
        out.extend(sum.as_bytes());
        out.extend(path);
        out
    }

    /// Bytes of the head, and of the whole file.
    fn ends(&self) -> Option<(u64, u64)> {
        let head = (HEAD + self.original.relative.len()) as u64;
        Some((head, head.checked_add(self.ranges.checked_mul(8)?)?.checked_add(self.kept)?))
    }

    fn read(file: &File) -> Result<Head, Refusal> {
        let mut fixed = [0; HEAD];
        read_at(file, 0, &mut fixed)?;
        let word = |i: usize| fixed[i * 8..].first_chunk().map_or(0, |b| u64::from_le_bytes(*b));
        let [size, written, identity, ranges, kept, path, whole] = [1, 2, 3, 4, 5, 6, 7].map(word);
        if fixed[..8] != MAGIC || path > PATH as u64 {
            return Err(DAMAGED);
        }
        let mut text = vec![0; path as usize];
        read_at(file, HEAD as u64, &mut text)?;
        let sum = blake3::Hasher::new().update(&fixed[..HEAD_SUM]).update(&text).finalize();
        if sum.as_bytes() != &fixed[HEAD_SUM..] {
            return Err(DAMAGED);
        }
        let mut body = [0; 32];
        body.copy_from_slice(&fixed[64..HEAD_SUM]);
        let original = Original { relative: String::from_utf8(text).map_err(|_| DAMAGED)?, identity, size, written };
        let head = Head { original, whole: whole != 0, ranges, kept, body };
        let length = file.metadata().map_err(|_| IO)?.len();
        if head.ends().is_none_or(|(_, end)| end != length) { Err(DAMAGED) } else { Ok(head) }
    }
}

/// The head of the copy at `path`, and its file's length checked against it; `None`:
/// there is no such file. The bytes kept are not read.
pub fn head(path: &Path) -> Result<Option<Head>, Refusal> {
    match File::open(path) {
        Ok(file) => Head::read(&file).map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(IO),
    }
}

/// An open rest, whole when it was opened.
pub struct Rest {
    pub head: Head,
    /// The copy that is open.
    pub path: PathBuf,
    file: File,
    /// The kept ranges in order ([`word`]), and of each its first unit among those kept.
    table: Vec<u64>,
    at: Vec<u32>,
    /// Where the bytes kept begin.
    kept_at: u64,
}

impl Rest {
    /// Opens the copy at `path` and reads all of it once: a damaged one is refused.
    pub fn open(path: &Path) -> Result<Rest, Refusal> {
        const STEP: usize = 1 << 20;
        let file = File::open(path).map_err(|_| IO)?;
        let head = Head::read(&file)?;
        let (start, end) = head.ends().ok_or(DAMAGED)?;
        let mut words = vec![0; head.ranges as usize * 8];
        read_at(&file, start, &mut words)?;
        let mut sum = blake3::Hasher::new();
        sum.update(&words);
        let kept_at = start + words.len() as u64;
        let mut step = vec![0; STEP.min(head.kept as usize)];
        let mut at = kept_at;
        while at < end {
            let now = step.len().min((end - at) as usize);
            read_at(&file, at, &mut step[..now])?;
            sum.update(&step[..now]);
            at += now as u64;
        }
        if sum.finalize().as_bytes() != &head.body {
            return Err(DAMAGED);
        }
        let table: Vec<u64> = words.chunks_exact(8).filter_map(|b| b.first_chunk().map(|b| u64::from_le_bytes(*b))).collect();
        let mut units = 0u64;
        let mut before = Vec::with_capacity(table.len());
        for word in &table {
            before.push(u32::try_from(units).map_err(|_| DAMAGED)?);
            units += word & ((1 << LENGTH) - 1);
        }
        Ok(Rest { head, path: path.to_path_buf(), file, table, at: before, kept_at })
    }

    /// The bytes of the original from `offset` on.
    pub fn read(&self, offset: u64, out: &mut [u8]) -> Result<(), Refusal> {
        read_at(&self.file, self.place(offset, out.len() as u64)?, out)
    }

    /// Where this file has the `bytes` of the original from `offset` on. They lie in one
    /// range or were not kept: ranges that touch are one ([`merged`]).
    pub fn place(&self, offset: u64, bytes: u64) -> Result<u64, Refusal> {
        let i = self.table.partition_point(|&w| (w >> LENGTH) * UNIT <= offset).checked_sub(1).ok_or(NOT_KEPT)?;
        let (from, to) = range(self.table[i], self.head.original.size);
        if offset.checked_add(bytes).is_none_or(|end| end > to) {
            return Err(NOT_KEPT);
        }
        Ok(self.kept_at + u64::from(self.at[i]) * UNIT + (offset - from))
    }
}

/// Where bytes of an original come from.
pub enum Source {
    Original(File),
    /// The original was taken out: what its rest has, else [`NOT_KEPT`].
    Rest(Box<Rest>),
}

impl Source {
    /// Fills `out` with the bytes from `at` on.
    pub fn read(&self, at: u64, out: &mut [u8]) -> Result<(), Refusal> {
        match self {
            Source::Original(file) => read_at(file, at, out),
            Source::Rest(rest) => rest.read(at, out),
        }
    }

    /// The size of the original.
    pub fn size(&self) -> Result<u64, Refusal> {
        match self {
            Source::Original(file) => file.metadata().map(|m| m.len()).map_err(|_| IO),
            Source::Rest(rest) => Ok(rest.head.original.size),
        }
    }
}

/// The range `from..to` as its word in the table.
fn word((from, to): (u64, u64)) -> Result<u64, Refusal> {
    let units = (to - from).div_ceil(UNIT);
    if units >> LENGTH != 0 || from / UNIT >> (64 - LENGTH) != 0 {
        return Err(make::SHAPE);
    }
    Ok((from / UNIT) << LENGTH | units)
}

/// The range of a word, in an original of `size` bytes.
fn range(word: u64, size: u64) -> (u64, u64) {
    let from = (word >> LENGTH) * UNIT;
    (from, (from + (word & ((1 << LENGTH) - 1)) * UNIT).min(size))
}

/// Fills `out` from `at` on. A file that ends before is damaged.
fn read_at(file: &File, mut at: u64, mut out: &mut [u8]) -> Result<(), Refusal> {
    let _disk = DiskWork::enter();
    while !out.is_empty() {
        let n = file.seek_read(out, at).map_err(|_| IO)?;
        if n == 0 {
            return Err(DAMAGED);
        }
        note(Signal::Convert);
        at += n as u64;
        out = &mut out[n..];
    }
    Ok(())
}

#[cfg(test)]
pub(in crate::dstorage) mod tests;
