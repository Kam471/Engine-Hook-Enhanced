//! The room on the game data folder's drive, against what the first start needs: the
//! whole conversion, or the little that is kept while the original files are read.

use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use enginehook_adapter::dstorage::on_demand::{self, Way};
use enginehook_adapter::dstorage::texture_store::stamp;
use enginehook_host::layout;

const GB: u64 = 1 << 30;
/// The converted game data.
const CONVERSION: u64 = 190 * GB;
/// Free space the reading of the original files wants for shaders and what it keeps.
const STREAMED: u64 = 12 * GB;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Room {
    /// The original files are read while playing: nothing big is converted.
    pub streams: bool,
    /// The game's files were prepared by this version: nothing big is left.
    pub converted: bool,
    /// Bytes of the conversion there already (it was interrupted).
    pub stored: u64,
    /// Bytes free on the drive, when it says so.
    pub free: Option<u64>,
}

impl Room {
    /// `choice`: what the player set for [`on_demand::CHOICE`].
    pub fn of(cache: &Path, choice: Option<&str>) -> Room {
        let store = cache.join(layout::ASSETS);
        // The textures are converted last but for the shaders.
        let whole = on_demand::whole(&store);
        let streams = matches!(on_demand::way(choice, whole), Way::Streamed(_));
        // A stamp of the streaming says nothing of the whole conversion.
        let converted = whole || streams && stamp::converted(&store);
        let files = walkdir::WalkDir::new(&store).into_iter().flatten().filter_map(|e| e.metadata().ok()).filter(|m| m.is_file());
        let stored = if converted { 0 } else { files.map(|m| m.len()).sum() };
        Room { streams, converted, stored, free: free(cache) }
    }

    /// Bytes the conversion still needs.
    pub fn needed(self) -> u64 {
        match (self.converted, self.streams) {
            (true, _) => 0,
            (false, true) => STREAMED,
            (false, false) => CONVERSION.saturating_sub(self.stored),
        }
    }

    /// Bytes missing for a conversion of everything, whatever is chosen now. A
    /// drive that does not say what is free is taken at its word later.
    pub fn short_of_all(self) -> u64 {
        let there = if self.converted && !self.streams { CONVERSION } else { self.stored };
        CONVERSION.saturating_sub(there).saturating_sub(self.free.unwrap_or(CONVERSION))
    }

    pub fn is_short(self) -> bool {
        self.free.is_some_and(|free| free < self.needed())
    }

    /// What the Play page says.
    pub fn text(self) -> String {
        if self.streams {
            return "The game's own files are read while you play. Shaders and a small cache need some room.".to_owned();
        }
        if self.converted {
            return "The game's files are converted. Later starts skip that work.".to_owned();
        }
        let free = self.free.map_or_else(|| "an unknown amount of".to_owned(), |f| format!("{} GB", f / GB));
        let more = if self.stored >= GB { " more" } else { "" };
        format!("The conversion needs about {} GB{more} on the drive of the game data folder, which has {free} free.", self.needed().div_ceil(GB))
    }
}

/// Free bytes for this user where `path` is, or will be made.
fn free(path: &Path) -> Option<u64> {
    let there = path.ancestors().find(|p| p.is_dir())?;
    let wide: Vec<u16> = there.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0u64;
    // SAFETY: a terminated path and one output.
    let ok = unsafe {
        windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut())
    };
    (ok != 0).then_some(free)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_is_asked_only_before_the_conversion() {
        let dir = tempfile::tempdir().unwrap();
        let room = Room::of(&dir.path().join("not/made/yet"), Some("all"));
        assert!(!room.streams && !room.converted && room.stored == 0 && room.free.is_some());
        let short = Room { streams: false, converted: false, stored: 0, free: Some(50 * GB) };
        assert!(short.is_short());
        assert_eq!(short.text(), "The conversion needs about 190 GB on the drive of the game data folder, which has 50 GB free.");
        let half = Room { stored: 150 * GB, ..short };
        assert!(!half.is_short() && half.text().contains("about 40 GB more"), "{}", half.text());
        assert!(!Room { converted: true, ..short }.is_short());
        // The whole conversion is measured whatever is chosen.
        assert_eq!((short.short_of_all(), half.short_of_all()), (140 * GB, 0));
        assert_eq!(Room { streams: true, ..short }.short_of_all(), 140 * GB);
        assert_eq!((Room { free: None, ..short }.short_of_all(), Room { converted: true, ..short }.short_of_all()), (0, 0));
        // Unasked, nothing big is converted.
        let streams = Room::of(&dir.path().join("not/made/yet"), None);
        assert!(streams.streams && !streams.converted && streams.needed() == STREAMED);
        assert!(!Room { streams: true, ..short }.is_short());
        assert!(!streams.text().contains("190"));
    }
}
