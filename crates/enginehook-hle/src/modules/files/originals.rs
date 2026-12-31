//! The measuring build's record of the title's `ReadFile` calls on the game's
//! archives ([`enginehook_telemetry::original_reads`]). Without telemetry
//! nothing here does anything.

use enginehook_telemetry::original_reads::{self, CALLERS, Read, Way};
use windows_sys::Win32::Storage::FileSystem::{FILE_CURRENT, SetFilePointerEx};
use windows_sys::Win32::System::IO::OVERLAPPED;

use super::Handle;

/// The title opened `path` (host, with its NUL) as `handle`.
pub(super) fn opened<P: AsRef<[u16]>>(handle: Handle, path: impl FnOnce() -> P) {
    if enginehook_telemetry::enabled() {
        let path = path();
        let path = path.as_ref();
        original_reads::opened(handle as usize, path.strip_suffix(&[0]).unwrap_or(path));
    }
}

/// The title is about to read `len` bytes of `handle`: asked before the
/// read, which moves the place a handle stands at.
pub(super) fn read(handle: Handle, len: u32, overlapped: *const OVERLAPPED) {
    if !original_reads::is_original_handle(handle as usize) {
        return;
    }
    original_reads::handle_read(handle as usize, &Read {
        way: Way::Handle,
        offset: place(handle, overlapped),
        bytes: len,
        unpacked: len,
        codec: 0,
        site: "-",
        callers: enginehook_seam::stack::title_offsets::<CALLERS>(),
    });
}

/// Where the read starts: the title's record names it, or the handle stands there.
fn place(handle: Handle, overlapped: *const OVERLAPPED) -> u64 {
    if !overlapped.is_null() {
        // SAFETY: the title's record for this read, filled before the call.
        let at = unsafe { (*overlapped).Anonymous.Anonymous };
        return u64::from(at.Offset) | u64::from(at.OffsetHigh) << 32;
    }
    let mut at = 0;
    // SAFETY: the title's open handle and one output; a move by 0 moves nothing.
    let ok = unsafe { SetFilePointerEx(handle, 0, &mut at, FILE_CURRENT) };
    if ok == 0 { u64::MAX } else { at as u64 }
}

#[cfg(test)]
mod tests {
    use std::io::{Seek as _, SeekFrom};
    use std::os::windows::io::AsRawHandle as _;

    use super::*;

    #[test]
    fn the_place_is_the_records_or_the_handles() {
        let mut file = tempfile::tempfile().unwrap();
        file.seek(SeekFrom::Start(0x1234)).unwrap();
        let handle = file.as_raw_handle();
        assert_eq!(place(handle, std::ptr::null()), 0x1234);
        assert_eq!(file.stream_position().unwrap(), 0x1234, "asking moves nothing");
        // SAFETY: plain data.
        let mut record: OVERLAPPED = unsafe { std::mem::zeroed() };
        record.Anonymous.Anonymous.Offset = 5;
        record.Anonymous.Anonymous.OffsetHigh = 1;
        assert_eq!(place(handle, &record), 0x1_0000_0005);
    }
}
