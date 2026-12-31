//! The measuring build's record of every read that reaches an original archive
//! of the game (`.rpf`, `.ttpf`) while it runs (`original-reads.tsv`): file,
//! place, length and the title functions that asked. The offline example
//! `original_reads` of the adapter holds it against the archives' indexes and
//! says which reads fall outside of what the converted data could answer. A read
//! that the converted data answered never reaches an original and is not here.
//!
//! # Cost
//! One lock and one push a read; a thread of ours writes the rows every
//! [`DRAIN`], so a process that dies loses at most that. [`ROOM`] rows not
//! yet written are kept, more are lost and counted (`#lost`).
//!
//! # File
//! Tab-separated, a header line, then rows. `#file <number> <path>` names a file
//! before its first row. Offsets and addresses are hexadecimal.

use std::collections::HashMap;
use std::fmt::Write as _;

/// Title functions a row names, innermost first.
pub const CALLERS: usize = 4;
/// Between two writes.
pub const DRAIN: std::time::Duration = std::time::Duration::from_millis(500);
/// Rows held at most between two writes.
pub const ROOM: usize = 1 << 20;
/// The first line.
pub const HEADER: &str = "ms\tway\tfile\toffset\tbytes\tunpacked\tcodec\tsite\tcallers\n";

/// Who read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// A DirectStorage request of the title's.
    Storage,
    /// `ReadFile` on a handle.
    Handle,
}

/// One read.
#[derive(Clone, Copy, Debug)]
pub struct Read {
    pub way: Way,
    /// `u64::MAX`: the handle did not say where it stood.
    pub offset: u64,
    pub bytes: u32,
    pub unpacked: u32,
    /// The adapter's codec code (0: as it lies).
    pub codec: u8,
    /// The read hook it came through; `-` for none.
    pub site: &'static str,
    /// Offsets in the title's image; 0 where there is none.
    pub callers: [u32; CALLERS],
}

/// Whether `path` names an original archive.
pub fn is_original(path: &[u16]) -> bool {
    let ends = |with: &str| {
        path.len() >= with.len()
            && path[path.len() - with.len()..].iter().zip(with.bytes()).all(|(&c, w)| u8::try_from(c).is_ok_and(|c| c.eq_ignore_ascii_case(&w)))
    };
    ends(".rpf") || ends(".ttpf")
}

/// The rows not yet written, and the numbers of the files and handles seen.
#[derive(Default)]
struct Book {
    files: HashMap<Box<[u16]>, u32>,
    handles: HashMap<usize, u32>,
    text: String,
    rows: usize,
    lost: u64,
}

impl Book {
    fn file(&mut self, path: &[u16]) -> u32 {
        if let Some(&number) = self.files.get(path) {
            return number;
        }
        let number = self.files.len() as u32;
        self.files.insert(path.into(), number);
        let _ = writeln!(self.text, "#file\t{number}\t{}", String::from_utf16_lossy(path));
        number
    }

    /// `handle` is now one of `path`, or of a file that is no original.
    fn opened(&mut self, handle: usize, path: &[u16]) {
        if is_original(path) {
            let number = self.file(path);
            self.handles.insert(handle, number);
        } else {
            self.handles.remove(&handle);
        }
    }

    fn row(&mut self, ms: u64, file: u32, read: &Read) {
        if self.rows >= ROOM {
            self.lost += 1;
            return;
        }
        self.rows += 1;
        let way = match read.way {
            Way::Storage => "storage",
            Way::Handle => "handle",
        };
        let _ = write!(self.text, "{ms}\t{way}\t{file}\t{:#x}\t{}\t{}\t{:#x}\t{}\t", read.offset, read.bytes, read.unpacked, read.codec, read.site);
        let mut named = false;
        for caller in read.callers.iter().filter(|c| **c != 0) {
            let _ = write!(self.text, "{}{caller:#x}", if named { ">" } else { "" });
            named = true;
        }
        self.text.push_str(if named { "\n" } else { "-\n" });
    }

    fn take(&mut self) -> String {
        self.rows = 0;
        let mut text = std::mem::take(&mut self.text);
        if self.lost != 0 {
            let _ = writeln!(text, "#lost\t{}", std::mem::take(&mut self.lost));
        }
        text
    }
}

#[cfg(feature = "enabled")]
pub use on::{handle_read, is_original_handle, opened, start, storage_read};

/// Keeps nothing without telemetry.
#[cfg(not(feature = "enabled"))]
#[inline(always)]
pub fn opened(_handle: usize, _path: &[u16]) {}

/// No handle is known without telemetry.
#[cfg(not(feature = "enabled"))]
#[inline(always)]
pub const fn is_original_handle(_handle: usize) -> bool {
    false
}

/// Records nothing without telemetry.
#[cfg(not(feature = "enabled"))]
#[inline(always)]
pub fn storage_read(_path: &[u16], _read: impl FnOnce() -> Read) {}

/// Records nothing without telemetry.
#[cfg(not(feature = "enabled"))]
#[inline(always)]
pub fn handle_read(_handle: usize, _read: &Read) {}

#[cfg(feature = "enabled")]
mod on {
    use std::io::Write as _;
    use std::path::Path;
    use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};
    use std::time::Instant;

    use super::{Book, DRAIN, HEADER, Read, is_original};

    static BOOK: LazyLock<Mutex<Book>> = LazyLock::new(Mutex::default);
    static SINCE: OnceLock<Instant> = OnceLock::new();

    fn book() -> MutexGuard<'static, Book> {
        BOOK.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn ms() -> Option<u64> {
        SINCE.get().map(|since| since.elapsed().as_millis() as u64)
    }

    /// `handle` was opened on `path` (no NUL). Every open of the title is told:
    /// Windows gives a closed handle's number out again.
    pub fn opened(handle: usize, path: &[u16]) {
        book().opened(handle, path);
    }

    /// Whether `handle` reads an original archive.
    pub fn is_original_handle(handle: usize) -> bool {
        SINCE.get().is_some() && book().handles.contains_key(&handle)
    }

    /// A DirectStorage read of the file at `path` is about to be queued.
    pub fn storage_read(path: &[u16], read: impl FnOnce() -> Read) {
        let Some(ms) = ms().filter(|_| is_original(path)) else { return };
        let read = read();
        let mut book = book();
        let file = book.file(path);
        book.row(ms, file, &read);
    }

    /// `ReadFile` of `handle`.
    pub fn handle_read(handle: usize, read: &Read) {
        let Some(ms) = ms() else { return };
        let mut book = book();
        if let Some(&file) = book.handles.get(&handle) {
            book.row(ms, file, read);
        }
    }

    /// Starts the record into `path`.
    pub fn start(path: &Path) -> std::io::Result<()> {
        // The title's paths are whole ones: the filter names the game folder `<game>`.
        let mut out = enginehook_contract::privacy::Lines::new(std::fs::File::create(path)?);
        out.write_all(HEADER.as_bytes())?;
        std::thread::Builder::new().name("original-reads".into()).spawn(move || {
            loop {
                std::thread::sleep(DRAIN);
                let text = book().take();
                if out.write_all(text.as_bytes()).is_err() {
                    // A full disk ends the record, never the run.
                    return;
                }
            }
        })?;
        let _ = SINCE.set(Instant::now());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    const READ: Read = Read { way: Way::Handle, offset: 0x1000, bytes: 4096, unpacked: 4096, codec: 0, site: "-", callers: [0x10, 0x20, 0, 0] };

    #[test]
    fn only_the_archives_are_originals() {
        assert!(is_original(&wide(r"G:\levels.RPF")) && is_original(&wide("a.ttpf")));
        assert!(!is_original(&wide("store.data")) && !is_original(&wide("rpf")) && !is_original(&[]));
    }

    #[test]
    fn a_file_is_named_once_before_its_rows() {
        let mut book = Book::default();
        for _ in 0..2 {
            let file = book.file(&wide("a.rpf"));
            book.row(7, file, &READ);
        }
        assert_eq!(book.take(), "#file\t0\ta.rpf\n7\thandle\t0\t0x1000\t4096\t4096\t0x0\t-\t0x10>0x20\n7\thandle\t0\t0x1000\t4096\t4096\t0x0\t-\t0x10>0x20\n");
        let file = book.file(&wide("a.rpf"));
        book.row(8, file, &Read { callers: [0; CALLERS], ..READ });
        assert_eq!(book.take(), "8\thandle\t0\t0x1000\t4096\t4096\t0x0\t-\t-\n");
    }

    #[test]
    fn a_handle_number_given_out_again_is_the_new_file() {
        let mut book = Book::default();
        book.opened(4, &wide("a.rpf"));
        book.opened(8, &wide("b.ttpf"));
        book.opened(4, &wide("save.dat"));
        assert_eq!(book.handles.into_iter().collect::<Vec<_>>(), [(8, 1)]);
    }

    #[test]
    fn rows_beyond_the_room_are_counted() {
        let mut book = Book { rows: ROOM - 1, ..Book::default() };
        for _ in 0..3 {
            book.row(1, 0, &READ);
        }
        assert!(book.take().ends_with("#lost\t2\n"));
        assert_eq!(book.take(), "");
    }
}
