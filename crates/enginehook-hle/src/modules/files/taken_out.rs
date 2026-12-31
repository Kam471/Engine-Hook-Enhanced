//! The files of the game that were taken out on purpose and are played from what was
//! kept of them. The graphics side knows them and opens and reads them (seam
//! `content/taken-out-files`); here the title is only told that such a file is there. It asks
//! that with `GetFileAttributesW` before it opens one through DirectStorage. Any other
//! way to the file finds nothing: that is a stop by name, never "not found".

use std::sync::OnceLock;

use enginehook_contract::refusal::{Refusal, Value, stop_with};
use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_ARCHIVE;

use super::*;

const SEAM: &str = "content/taken-out-files";
/// A file that was taken out was asked for by its path in another way.
const OTHERWISE: Refusal = Refusal::new("taken-out-file-by-path");
/// A folder that a file was taken out of was listed: the list would lack it.
const LISTED: Refusal = Refusal::new("taken-out-folder-listed");

/// Who knows the files; both are asked with a host path.
pub struct TakenOut {
    /// Whether this file was taken out.
    pub file: fn(&[u16]) -> bool,
    /// Whether a file that was taken out would be in the list of this pattern.
    pub listed: fn(&[u16]) -> bool,
}

static KNOWN: OnceLock<TakenOut> = OnceLock::new();

/// Names who knows the files, once, before the title starts. Without it none is out.
pub fn taken_out_by(known: TakenOut) {
    if KNOWN.set(known).is_err() {
        tracing::warn!("files: who knows the files taken out was named twice; the first stays");
    }
}

/// The attributes of the file at the host `path`, which the host did not find, if it was
/// taken out.
pub(super) fn attributes(path: *const u16) -> Option<u32> {
    let known = KNOWN.get()?;
    (known.file)(units(path)).then_some(FILE_ATTRIBUTE_ARCHIVE)
}

/// `call` did not find `path`: a stop if that file was taken out.
pub(super) fn not_found(call: &'static str, asked: Asked, path: &str) {
    let Some(known) = KNOWN.get().filter(|_| asked != Asked::Change) else { return };
    let host: Vec<u16> = path.encode_utf16().collect();
    if (known.file)(&host) {
        stop_with(SEAM, OTHERWISE, &[("call", Value::Show(&call)), ("file", Value::Show(&path))]);
    }
}

/// `call` is about to list the host `pattern`.
pub(super) fn listing(call: &'static str, pattern: *const u16) {
    let Some(known) = KNOWN.get() else { return };
    if (known.listed)(units(pattern)) {
        stop_with(SEAM, LISTED, &[("call", Value::Show(&call)), ("pattern", Value::Show(&failed::shown(pattern)))]);
    }
}

#[cfg(test)]
mod tests;
