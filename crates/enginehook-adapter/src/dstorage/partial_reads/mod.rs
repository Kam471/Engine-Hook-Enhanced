//! Seam `content/partial-device-reads`: a read of a packed file that ends
//! inside one of its pieces is answered from the converted data.
//!
//! The title reads an entry of an archive in two ways. Whole pieces go through
//! its DirectStorage read, whose call we already take, so they come from the
//! store. A read that starts or ends inside a piece goes through a streaming
//! read: the handle's 64 KiB buffer is filled with the packed bytes of the
//! archive, and as much as was asked for is unpacked.
//!
//! [`stream_read`] stands in place of the streaming read. For an entry the
//! title itself would read by whole pieces, it reads the whole piece, through
//! the title's own function, into that same buffer, and hands out the part that
//! was asked for; the next read goes on in the buffer. Every other entry
//! (encrypted, packed in one stream) goes to the title's function.
//!
//! Where the piece stands is kept in the title's own fields of its stream
//! ([`Stream`]): they stay true for the title's seek and its whole-piece read.
//! A piece of ours is told from one of the title's by its source pointer, which
//! the title's stream never has empty inside a piece.

mod install;
#[cfg(test)]
mod tests;

use std::mem::offset_of;
use std::sync::atomic::{AtomicUsize, Ordering};

use enginehook_contract::refusal::{Refusal, Value, hex, stop};
use enginehook_formats::rpf9::toc::{self, ATTR_RANGES, Piece};
use enginehook_telemetry::{count, counters};

use super::refuse_with;

pub use install::{audit, install, install_table};

/// Seam of the reads that end inside a piece.
pub const SEAM: &str = "content/partial-device-reads";

const NOT_INSTALLED: Refusal = Refusal::new("partial-reads-hook-without-install");
/// An entry the title reads by whole pieces has no table of them.
const NO_RANGES: Refusal = Refusal::new("partial-reads-no-ranges");
/// A piece of a format we do not know, an empty one, or one larger than the
/// handle's buffer (no shipped one is).
const PIECE: Refusal = Refusal::new("partial-reads-piece-shape");

counters! {
    // Pieces read whole for a read that wanted a part.
    pub PIECES = "dstorage/partial-read-pieces";
    // Reads answered from such a piece.
    pub READS = "dstorage/partial-reads";
}

/// The handle's buffer.
const BUFFER: usize = 0x1_0000;
/// The device's vtable slot that answers an entry's row of an attribute.
const ATTRIBUTE_SLOT: usize = 0x3F8;

/// The title's file handle over an archive's entry.
#[repr(C)]
struct Handle {
    buffer: [u8; BUFFER],
    device: usize,
    entry: u64,
    /// The next byte the reader gets, in the unpacked file.
    position: u64,
    /// The next byte to read, in the packed one.
    stored: u64,
    stream: *mut Stream,
}

#[repr(C)]
struct Stream {
    /// The next packed byte in the buffer; empty while the buffer holds a
    /// piece of ours, unpacked.
    source: usize,
    /// Packed bytes left there.
    available: u64,
    _between: [u64; 9],
    entry: u32,
    /// The piece the stream stands in.
    piece: u32,
    /// Packed bytes of it that are used; 0 = the piece is not begun.
    source_offset: u64,
    /// Unpacked bytes of it that were handed out.
    offset: u64,
}

const _: () = assert!(offset_of!(Handle, entry) == 0x10008 && offset_of!(Handle, stream) == 0x10020);
const _: () = assert!(offset_of!(Stream, piece) == 92 && offset_of!(Stream, offset) == 104);

type StreamRead = extern "system" fn(usize, *mut Handle, *mut u8, u32) -> u64;
/// Reads and waits; moves both positions on.
type WholePieces = extern "system" fn(usize, *mut Handle, u32, u32, *mut u8, u32, u32) -> u64;
/// Whether a read of `bytes` is made by whole pieces: the archive is on the
/// title's DirectStorage device, the entry has pieces, is not encrypted, and
/// the next piece is no larger.
type RangeReady = extern "system" fn(usize, *mut Handle, u32) -> u8;
type Attribute = extern "system" fn(usize, u64, u32) -> *const u8;

/// The title's streaming read as it was, set by its detour.
static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static WHOLE_PIECES: AtomicUsize = AtomicUsize::new(0);
static RANGE_READY: AtomicUsize = AtomicUsize::new(0);

fn installed(address: &AtomicUsize) -> usize {
    match address.load(Ordering::Acquire) {
        0 => stop(SEAM, NOT_INSTALLED),
        address => address,
    }
}

extern "system" fn stream_read(device: usize, handle: *mut Handle, destination: *mut u8, bytes: u32) -> u64 {
    // SAFETY: the title's functions, decoded from the verified rows.
    let (ready, whole) = unsafe {
        (std::mem::transmute::<usize, RangeReady>(installed(&RANGE_READY)), std::mem::transmute::<usize, WholePieces>(installed(&WHOLE_PIECES)))
    };
    // SAFETY: the title's device, handle and destination of `bytes`, which only
    // this thread uses during the call.
    match unsafe { serve(ready, whole, device, handle, destination, bytes) } {
        Some(done) => done,
        None => {
            // SAFETY: the function as the title wrote it.
            let original = unsafe { std::mem::transmute::<usize, StreamRead>(installed(&ORIGINAL)) };
            original(device, handle, destination, bytes)
        }
    }
}

/// The read from whole pieces: the bytes handed out, fewer than asked for at
/// the entry's end. `None`: the entry is not read by pieces, or stands at its
/// end; nothing was touched.
///
/// # Safety
/// `device` and `handle` are the title's, or a test's of the same layout, and
/// `destination` takes `bytes`; no other thread uses the handle.
unsafe fn serve(ready: RangeReady, whole: WholePieces, device: usize, handle: *mut Handle, destination: *mut u8, bytes: u32) -> Option<u64> {
    // SAFETY: by contract; the fields are read through raw pointers, since the
    // title's functions write them too.
    unsafe {
        let stream = (*handle).stream;
        let begun = (*stream).source_offset != 0;
        let ours = if begun { (*stream).source == 0 } else { ready(device, handle, u32::MAX) != 0 };
        if !ours {
            return None;
        }
        count!(READS);
        let ranges = Ranges::of(device, (*handle).entry as u32);
        let mut done = 0;
        while done < bytes && (*stream).piece < ranges.count {
            let index = (*stream).piece;
            let piece = ranges.piece(index);
            if (*stream).source_offset == 0 {
                (*handle).stored -= (*stream).available;
                let position = (*handle).position;
                whole(device, handle, index, 1, handle.cast(), piece.destination, piece.source + piece.pad);
                count!(PIECES);
                // That counts the piece as handed out: only the parts are.
                (*handle).position = position;
                (*stream).source = 0;
                (*stream).available = 0;
                (*stream).source_offset = u64::from(piece.source);
                (*stream).offset = 0;
            }
            let from = (*stream).offset as u32;
            let part = (piece.destination - from).min(bytes - done);
            std::ptr::copy_nonoverlapping(handle.cast::<u8>().add(from as usize), destination.add(done as usize), part as usize);
            done += part;
            (*handle).position += u64::from(part);
            (*stream).offset += u64::from(part);
            if from + part == piece.destination {
                (*stream).piece = index + 1;
                (*stream).source_offset = 0;
                (*stream).offset = 0;
            }
        }
        Some(u64::from(done))
    }
}

/// An entry's table of pieces, in the archive's index
/// ([`enginehook_formats::rpf9::toc::ranges`]).
struct Ranges {
    entry: u32,
    pieces: *const u8,
    count: u32,
    format: u8,
}

impl Ranges {
    /// # Safety
    /// `device` is the title's archive device with an entry `entry`.
    unsafe fn of(device: usize, entry: u32) -> Ranges {
        // SAFETY: the device's vtable; the row lies in the index it holds while
        // a file of it is open.
        unsafe {
            let slot = (*(device as *const usize) + ATTRIBUTE_SLOT) as *const Attribute;
            let row = (*slot)(device, ATTR_RANGES, entry);
            if row.is_null() {
                refuse_with(SEAM, NO_RANGES, &[("entry", Value::U(u64::from(entry)))]);
            }
            Ranges {
                entry,
                pieces: row.add(row.cast::<u32>().read_unaligned() as usize),
                count: u32::from(row.add(4).cast::<u16>().read_unaligned()),
                format: *row.add(7),
            }
        }
    }

    /// Piece `index`, below the count; one that does not fit the buffer stops.
    fn piece(&self, index: u32) -> Piece {
        // SAFETY: `index` is below the table's count.
        let coded = unsafe { self.pieces.cast::<u64>().add(index as usize).read_unaligned() };
        match fitting(coded, self.format) {
            Some(piece) => piece,
            None => refuse_with(
                SEAM,
                PIECE,
                &[("entry", Value::U(u64::from(self.entry))), ("piece", Value::U(u64::from(index))), ("coded", hex(coded)), ("format", Value::U(u64::from(self.format)))],
            ),
        }
    }
}

/// The piece `coded` names, if the handle's buffer can take it (pure).
fn fitting(coded: u64, format: u8) -> Option<Piece> {
    toc::piece(coded, format).ok().filter(|p| p.source != 0 && (1..=BUFFER).contains(&(p.destination as usize)))
}
