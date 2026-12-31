//! Seam `content/taken-out-files`: a file of the game that was taken out on purpose
//! ([`super::rest::gone`]) is opened and read from what was kept of it
//! ([`super::rest`]).
//!
//! The title opens an archive or a texture file in three steps, all by its path: is it
//! there (`GetFileAttributesW`, answered by our file layer), DirectStorage's
//! `OpenFile` (ours: [`super::title::com`]), and its own object of the file, which
//! [`open_file`] makes from the rest. What it then reads goes one of two ways:
//!
//! - DirectStorage: a packed piece or a texture comes from the stores, as for every
//!   file; the rest of the reads takes its place from the file object
//!   ([`super::title::com::File::place`]);
//! - `ReadFile`, for plain files: the title's one function for it, in whose place
//!   [`read_file`] answers.
//!
//! What was not kept stops by name. A file that is in its folder, on the list or
//! not, goes the title's own way.

mod install;
#[cfg(test)]
mod tests;

use std::borrow::Cow;
use std::ffi::c_void;
use std::mem::offset_of;
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use enginehook_contract::refusal::{Refusal, Value, hex, stop};
use enginehook_telemetry::{count, counters};

use super::paths::title_root;
use super::refuse_with;
use super::rest::{Rest, gone, make};
use super::texture_store::stored::under;
use super::title::com::{File, our_file};

pub use install::{audit, install, install_table};

/// Seam of the files taken out.
pub const SEAM: &str = "content/taken-out-files";

const NOT_INSTALLED: Refusal = Refusal::new("taken-out-hook-without-install");
const TWICE: Refusal = Refusal::new("taken-out-files-twice");
/// The node table of a texture file does not fit in the file.
const NODES: Refusal = Refusal::new("taken-out-node-table");
const MEMORY: Refusal = Refusal::new("taken-out-no-memory");

counters! {
    // Files of the game opened from their rest, and plain reads answered from one.
    pub OPENED = "dstorage/taken-out-opened";
    pub READS = "dstorage/taken-out-reads";
}

/// The rest of every file that is taken out, from before the title starts to its end.
static FILES: OnceLock<Vec<&'static Rest>> = OnceLock::new();

/// Opens the rest of every file that is on the list and not in `title_dir`, before the
/// title starts, and says how many there are. One without a whole rest is needed
/// itself.
pub fn hold(assets: &Path, title_dir: &Path) -> Result<usize, Refusal> {
    let files: Vec<&'static Rest> = rests(assets, title_dir)?.into_iter().map(|rest| &*Box::leak(Box::new(rest))).collect();
    let count = files.len();
    FILES.set(files).map_err(|_| TWICE)?;
    Ok(count)
}

fn rests(assets: &Path, title_dir: &Path) -> Result<Vec<Rest>, Refusal> {
    let mut rests = Vec::new();
    for ext in ["rpf", "ttpf"] {
        for original in gone::absent(assets, title_dir, ext)? {
            let rest = original.rest(assets).map_err(|_| gone::needed(std::slice::from_ref(&original)))?;
            make::mend(assets, &original, &rest);
            rests.push(rest);
        }
    }
    Ok(rests)
}

/// The rest of the file at the host path `host` (to its NUL, if it has one), when
/// that file is taken out.
pub(super) fn find(host: &[u16]) -> Option<&'static Rest> {
    let files = FILES.get().filter(|files| !files.is_empty())?;
    find_in(files, title_root(), host).copied()
}

/// Whether the title's file at the host path `host` is taken out: it is there for the
/// title.
pub fn is(host: &[u16]) -> bool {
    find(host).is_some()
}

/// Whether a file that is taken out would be in the list of the host pattern `host`.
pub fn is_listed(host: &[u16]) -> bool {
    let files = FILES.get().filter(|files| !files.is_empty());
    files.is_some_and(|files| listed_in(files, title_root(), host))
}

fn find_in<'a, 'r>(files: &'a [&'r Rest], root: &[u16], host: &[u16]) -> Option<&'a &'r Rest> {
    let path = relative(root, host)?;
    files.iter().find(|rest| rest.head.original.relative.eq_ignore_ascii_case(&path))
}

fn listed_in(files: &[&Rest], root: &[u16], host: &[u16]) -> bool {
    let Some(pattern) = relative(root, host) else { return false };
    let split = |path: &str| path.rsplit_once('\\').map_or((String::new(), path.to_ascii_lowercase()), |(folder, name)| (folder.to_ascii_lowercase(), name.to_ascii_lowercase()));
    let (folder, name) = split(&pattern);
    files.iter().map(|rest| split(&rest.head.original.relative)).any(|(of, file)| of == folder && (name.contains(['*', '?']) || name == file))
}

/// The host path `host` in the game's folder `root`, as [`super::rest::Original`] writes
/// it; `None`: it is not in there.
fn relative(root: &[u16], host: &[u16]) -> Option<String> {
    let (root, host) = (plain(root), plain(host));
    let path = String::from_utf16(under(&root, &host)?).ok()?;
    Some(path.split(['\\', '/']).filter(|part| !part.is_empty()).collect::<Vec<_>>().join("\\"))
}

/// `path` without the prefix the file layer gives to a long one.
fn plain(path: &[u16]) -> Cow<'_, [u16]> {
    let prefix = |text: &str| text.encode_utf16().collect::<Vec<u16>>();
    if let Some(share) = path.strip_prefix(&prefix(r"\\?\UNC\")[..]) {
        return [&prefix(r"\\")[..], share].concat().into();
    }
    path.strip_prefix(&prefix(r"\\?\")[..]).unwrap_or(path).into()
}

/// A read of `rest` was not kept: the log says which file to put back.
#[cold]
pub(super) fn not_kept(rest: &Rest, offset: u64, bytes: u64) {
    let original = &rest.head.original;
    tracing::error!(file = original.relative, offset, bytes, "a read of a file that was taken out asks for what was not kept of it");
    gone::needed(std::slice::from_ref(original));
}

/// The title's object of an open file (72 bytes).
#[repr(C)]
struct EngineFile {
    /// DirectStorage's file.
    source: *mut c_void,
    size: u64,
    /// The last write, as Windows counts it.
    written: u64,
    position: u64,
    /// The nodes of a texture file, in the title's memory; null for any other file.
    nodes: *mut u8,
    count: u32,
    _pad: u32,
    /// For the plain reads; a texture file has none.
    handle: isize,
    /// The first 16 bytes, or the 16 behind the nodes.
    trailer: [u8; 16],
}

const _: () = assert!(size_of::<EngineFile>() == 72 && offset_of!(EngineFile, nodes) == 0x20);
const _: () = assert!(offset_of!(EngineFile, handle) == 0x30 && offset_of!(EngineFile, trailer) == 0x38);

/// 1 January 1970 as Windows counts: steps of 100 ns since 1601.
const EPOCH: u64 = 116_444_736_000_000_000;
/// The first bytes of a texture file.
const TEXTURES: [u8; 4] = *b"RDS5";
/// Bits of the size in a texture file's head.
const SIZE_BITS: u32 = 40;

type OpenFile = extern "system" fn(*mut c_void, *const u16) -> *mut EngineFile;
type ReadFile = extern "system" fn(*mut EngineFile, u64, *mut u8, u32) -> u64;
type Alloc = extern "system" fn(usize) -> *mut u8;

static OPEN: AtomicUsize = AtomicUsize::new(0);
static READ: AtomicUsize = AtomicUsize::new(0);
static ALLOC: AtomicUsize = AtomicUsize::new(0);

fn installed(address: &AtomicUsize) -> usize {
    match address.load(Ordering::Acquire) {
        0 => stop(SEAM, NOT_INSTALLED),
        address => address,
    }
}

extern "system" fn open_file(source: *mut c_void, path: *const u16) -> *mut EngineFile {
    let Some(rest) = our_file(source).and_then(File::rest) else {
        // SAFETY: the function as the title wrote it.
        let original = unsafe { std::mem::transmute::<usize, OpenFile>(installed(&OPEN)) };
        return original(source, path);
    };
    // SAFETY: the title's allocator, from the verified row.
    let alloc = unsafe { std::mem::transmute::<usize, Alloc>(installed(&ALLOC)) };
    count!(OPENED);
    opened(rest, source, |bytes| alloc(bytes)).unwrap_or_else(|refusal| refuse_with(SEAM, refusal, &[("file", Value::Show(&rest.head.original.relative))]))
}

/// The title's object of the file `rest` is of, in memory from `alloc`: with the
/// title's own values, but no handle.
fn opened(rest: &Rest, source: *mut c_void, alloc: impl Fn(usize) -> *mut u8) -> Result<*mut EngineFile, Refusal> {
    let allocated = |bytes: usize| Some(alloc(bytes)).filter(|at| !at.is_null()).ok_or(MEMORY);
    let original = &rest.head.original;
    let mut head = [0; 16];
    rest.read(0, &mut head)?;
    let mut file = EngineFile {
        source,
        size: original.size,
        written: original.written / 100 + EPOCH,
        position: 0,
        nodes: std::ptr::null_mut(),
        count: 0,
        _pad: 0,
        handle: -1,
        trailer: head,
    };
    let [magic, count, size @ ..] = head.as_chunks::<4>().0 else { return Err(NODES) };
    if *magic == TEXTURES {
        file.count = u32::from_le_bytes(*count);
        file.size = u64::from_le_bytes(*size.as_flattened().first_chunk().ok_or(NODES)?) & ((1 << SIZE_BITS) - 1);
        let bytes = u64::from(file.count) * 8;
        if bytes + 32 > original.size {
            return Err(NODES);
        }
        let mut table = vec![0; bytes as usize + 16];
        rest.read(16, &mut table)?;
        let (nodes, trailer) = table.split_at(bytes as usize);
        file.trailer.copy_from_slice(trailer);
        file.nodes = allocated(nodes.len())?;
        // SAFETY: just allocated with that many bytes.
        unsafe { file.nodes.copy_from_nonoverlapping(nodes.as_ptr(), nodes.len()) };
    }
    let at = allocated(size_of::<EngineFile>())?.cast::<EngineFile>();
    // SAFETY: just allocated with its size, and aligned to 16 as all of the title's are.
    unsafe { at.write(file) };
    Ok(at)
}

extern "system" fn read_file(file: *mut EngineFile, offset: u64, destination: *mut u8, bytes: u32) -> u64 {
    // SAFETY: the title's live object.
    let of = unsafe { &*file };
    // Only a file of ours has neither nodes nor a handle.
    if of.nodes.is_null() && of.handle == -1
        && let Some(rest) = our_file(of.source).and_then(File::rest)
    {
        count!(READS);
        // SAFETY: the caller's destination of `bytes`.
        let out = unsafe { std::slice::from_raw_parts_mut(destination, bytes as usize) };
        if let Err(refusal) = rest.read(offset, out) {
            not_kept(rest, offset, u64::from(bytes));
            refuse_with(SEAM, refusal, &[("file", Value::Show(&rest.head.original.relative)), ("offset", hex(offset)), ("bytes", Value::U(u64::from(bytes)))]);
        }
        return 1;
    }
    // SAFETY: the function as the title wrote it.
    let original = unsafe { std::mem::transmute::<usize, ReadFile>(installed(&READ)) };
    original(file, offset, destination, bytes)
}
