//! A data file that another program's folder has too, by a hard link: a build
//! beside another one starts with its converted files (`start-from.txt` beside
//! the program) without a second copy of them. Play only reads the data file.
//! Whoever is to write into it gets a file of its own first, so that the other
//! folder's never changes.

use std::fs;
use std::path::Path;

use enginehook_contract::refusal::Refusal;

use super::{free_space, room};
use crate::refusals::{CACHE_DISK_FULL, CACHE_IO};

/// Whether the file at `path` has another name, in whichever folder. One that
/// is there and cannot be asked counts as shared.
pub(crate) fn is(path: &Path) -> bool {
    match fs::File::open(path) {
        Ok(file) => names(&file).is_none_or(|names| names > 1),
        Err(error) => error.kind() != std::io::ErrorKind::NotFound,
    }
}

#[cfg(windows)]
fn names(file: &fs::File) -> Option<u32> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle};
    // SAFETY: plain integers; all zeroes is a value of it.
    let mut about: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: a live file handle and a place for the answer.
    let said = unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut about) };
    (said != 0).then_some(about.nNumberOfLinks)
}

#[cfg(not(windows))]
fn names(file: &fs::File) -> Option<u32> {
    use std::os::unix::fs::MetadataExt;
    file.metadata().ok().map(|about| about.nlink() as u32)
}

/// Makes the file at `path` this folder's alone, by a copy in its place; one
/// that is already, or is not there, stays as it is. Call under the kind's lock.
pub(crate) fn own(path: &Path) -> Result<(), Refusal> {
    if !path.exists() || !is(path) {
        return Ok(());
    }
    let len = fs::metadata(path).map_err(|_| CACHE_IO)?.len();
    if path.parent().map_or(Err(CACHE_IO), free_space)? < len.saturating_add(1 << 30) {
        return Err(CACHE_DISK_FULL);
    }
    tracing::info!(bytes = len, "cache: the store's data file is shared with another folder; this one gets a copy to write into");
    let copy = path.with_extension("copy");
    let made = fs::copy(path, &copy).and_then(|_| fs::rename(&copy, path));
    made.map_err(|error| {
        let _ = fs::remove_file(&copy);
        room::refusal(&error)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_with_two_names_becomes_ones_own_and_the_other_stays() {
        let dir = tempfile::tempdir().unwrap();
        let (theirs, ours) = (dir.path().join("theirs"), dir.path().join("store.data"));
        fs::write(&theirs, b"payload").unwrap();
        assert!(!is(&theirs) && !is(&ours));
        own(&ours).unwrap();
        assert!(!ours.exists());
        fs::hard_link(&theirs, &ours).unwrap();
        assert!(is(&theirs) && is(&ours));
        own(&ours).unwrap();
        assert!(!is(&theirs) && !is(&ours));
        fs::write(&ours, b"other").unwrap();
        assert_eq!(fs::read(&theirs).unwrap(), b"payload");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }
}
