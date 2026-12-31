//! The part reads over a made-up archive device: 3 pieces of a file.

use super::*;

/// Unpacked sizes and packed sizes (with their pad) of the file's pieces.
const PIECES_OF: [(u32, u32, u32); 3] = [(0x1_0000, 0x5005, 0xB), (0x1_0000, 0x300D, 3), (0x120, 0x79, 7)];
const SIZE: u32 = 0x2_0120;
const STORED: u64 = 0x5010 + 0x3010 + 0x80;

fn byte(at: u64) -> u8 {
    (at * 31 + (at >> 8)) as u8
}

/// A device as the title's: its vtable first, then what the test needs.
#[repr(C)]
struct Device {
    vtable: *const usize,
    /// The row and its pieces, as in an index.
    row: Vec<u8>,
    by_pieces: bool,
    /// (piece, offset in the packed file) of each whole read.
    reads: Vec<(u32, u64)>,
}

extern "system" fn attribute(device: usize, name: u64, entry: u32) -> *const u8 {
    assert_eq!((name, entry), (ATTR_RANGES, 0x7_0003));
    // SAFETY: the test's device.
    unsafe { (*(device as *const Device)).row.as_ptr() }
}

extern "system" fn whole(device: usize, handle: *mut Handle, first: u32, pieces: u32, destination: *mut u8, bytes: u32, stored: u32) -> u64 {
    // SAFETY: the test's device and handle.
    unsafe {
        assert_eq!(pieces, 1);
        let (size, source, pad) = PIECES_OF[first as usize];
        assert_eq!((bytes, stored), (size, source + pad));
        (*(device as *mut Device)).reads.push((first, (*handle).stored));
        let start: u64 = PIECES_OF[..first as usize].iter().map(|p| u64::from(p.0)).sum();
        for at in 0..size {
            destination.add(at as usize).write(byte(start + u64::from(at)));
        }
        (*handle).position += u64::from(bytes);
        (*handle).stored += u64::from(stored);
    }
    u64::from(stored)
}

extern "system" fn ready(device: usize, handle: *mut Handle, bytes: u32) -> u8 {
    assert_eq!(bytes, u32::MAX);
    // SAFETY: as above.
    unsafe { u8::from((*(device as *const Device)).by_pieces && (*(*handle).stream).piece < 3) }
}

struct File {
    device: Box<Device>,
    handle: Box<Handle>,
    stream: Box<Stream>,
    _vtable: Vec<usize>,
}

fn file(by_pieces: bool) -> File {
    let mut vtable = vec![0usize; ATTRIBUTE_SLOT / 8 + 1];
    vtable[ATTRIBUTE_SLOT / 8] = attribute as *const () as usize;
    let mut row = vec![0u8; 0x18];
    row[0..4].copy_from_slice(&0x18u32.to_le_bytes());
    row[4..6].copy_from_slice(&3u16.to_le_bytes());
    row[7] = 4;
    for (size, source, pad) in PIECES_OF {
        let coded = u64::from(size) | u64::from((source + pad) >> 4) << 28 | u64::from(pad) << 52 | 3 << 56;
        row.extend(coded.to_le_bytes());
    }
    let device = Box::new(Device { vtable: vtable.as_ptr(), row, by_pieces, reads: Vec::new() });
    let mut stream = Box::new(Stream { source: 0, available: 0, _between: [0; 9], entry: 0, piece: 0, source_offset: 0, offset: 0 });
    let handle = Box::new(Handle { buffer: [0; BUFFER], device: 0, entry: 0x7_0003, position: 0, stored: 0, stream: &mut *stream });
    File { device, handle, stream, _vtable: vtable }
}

impl File {
    fn read(&mut self, bytes: u32) -> Option<Vec<u8>> {
        let mut out = vec![0xEE; bytes as usize];
        // SAFETY: the test's own objects.
        let done = unsafe { serve(ready, whole, &raw mut *self.device as usize, &raw mut *self.handle, out.as_mut_ptr(), bytes) }?;
        assert!(out[done as usize..].iter().all(|b| *b == 0xEE), "nothing past what was handed out");
        out.truncate(done as usize);
        Some(out)
    }

    fn state(&self) -> (u64, u64, u32, u64) {
        (self.handle.position, self.handle.stored, self.stream.piece, self.stream.offset)
    }
}

fn content(from: u64, to: u64) -> Vec<u8> {
    (from..to).map(byte).collect()
}

#[test]
fn a_header_and_the_rest_come_from_one_piece() {
    let mut f = file(true);
    assert_eq!(f.read(16).unwrap(), content(0, 16));
    assert_eq!(f.state(), (16, 0x5010, 0, 16));
    assert_eq!(f.read(100).unwrap(), content(16, 116));
    assert_eq!(f.device.reads, [(0, 0)], "the piece is read once");
    // Over the end of the piece and into the next.
    assert_eq!(f.read(0x1_0000).unwrap(), content(116, 0x1_0074));
    assert_eq!(f.device.reads, [(0, 0), (1, 0x5010)]);
    assert_eq!(f.state(), (0x1_0074, 0x8020, 1, 0x74));
}

#[test]
fn the_end_of_the_entry_gives_what_there_is_and_then_goes_to_the_title() {
    let mut f = file(true);
    f.read(SIZE - 0x20).unwrap();
    assert_eq!(f.read(0x100).unwrap(), content(u64::from(SIZE) - 0x20, u64::from(SIZE)));
    assert_eq!(f.state(), (u64::from(SIZE), STORED, 3, 0));
    assert_eq!((f.stream.source_offset, f.stream.available), (0, 0));
    assert_eq!(f.read(1), None, "as after a read of whole pieces up to the end");
}

#[test]
fn the_titles_whole_piece_read_goes_on_from_a_begun_piece() {
    let mut f = file(true);
    f.read(16).unwrap();
    // The begun piece through this function, then whole ones.
    f.read(0x1_0000 - 16).unwrap();
    assert_eq!(f.state(), (0x1_0000, 0x5010, 1, 0));
    f.handle.stored -= f.stream.available;
    let mut out = vec![0; 0x1_0000];
    whole(&raw mut *f.device as usize, &raw mut *f.handle, 1, 1, out.as_mut_ptr(), 0x1_0000, 0x3010);
    assert_eq!(out, content(0x1_0000, 0x2_0000));
    // On to a piece.
    (f.stream.source, f.stream.available, f.stream.piece, f.stream.source_offset, f.stream.offset) = (0, 0, 2, 0, 0);
    assert_eq!(f.read(8).unwrap(), content(0x2_0000, 0x2_0008));
    assert_eq!(f.device.reads, [(0, 0), (1, 0x5010), (2, 0x8020)]);
}

#[test]
fn a_seek_back_reads_the_piece_again() {
    let mut f = file(true);
    f.read(0x1_0010).unwrap();
    // Positions, piece and offsets to 0.
    (f.handle.position, f.handle.stored) = (0, 0);
    (f.stream.available, f.stream.piece, f.stream.source_offset, f.stream.offset) = (0, 0, 0, 0);
    assert_eq!(f.read(4).unwrap(), content(0, 4));
    assert_eq!(f.device.reads, [(0, 0), (1, 0x5010), (0, 0)]);
}

#[test]
fn an_entry_not_read_by_pieces_and_a_piece_the_title_began_are_the_titles() {
    let mut f = file(false);
    assert_eq!(f.read(16), None);
    let mut f = file(true);
    (f.stream.source, f.stream.source_offset, f.stream.offset) = (0x1234, 0x40, 0x100);
    assert_eq!(f.read(16), None);
    assert_eq!(f.state(), (0, 0, 0, 0x100));
    assert!(f.device.reads.is_empty());
}

#[test]
fn packed_bytes_the_title_had_read_ahead_are_given_back() {
    let mut f = file(true);
    (f.handle.position, f.handle.stored) = (0x1_0000, 0x5010 + 0x40);
    (f.stream.source, f.stream.available, f.stream.piece) = (0x1234, 0x40, 1);
    assert_eq!(f.read(4).unwrap(), content(0x1_0000, 0x1_0004));
    assert_eq!(f.device.reads, [(1, 0x5010)]);
}

#[test]
fn a_piece_the_buffer_cannot_take_is_refused() {
    let coded = |size: u64| size | 0x10 << 28 | 3 << 56;
    assert!(fitting(coded(0x1_0000), 4).is_some());
    assert_eq!((fitting(coded(0x1_0010), 4), fitting(coded(0), 4), fitting(coded(0x100), 9)), (None, None, None));
    assert_eq!(fitting(0x100, 4), None, "no packed bytes");
}
