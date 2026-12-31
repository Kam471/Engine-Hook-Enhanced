//! The counters behind the figures, as Windows keeps them.

use std::fs::File;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::time::Instant;

use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::Storage::FileSystem::{FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, GetVolumeNameForVolumeMountPointW, GetVolumePathNameW};
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Ioctl::{DISK_PERFORMANCE, IOCTL_DISK_PERFORMANCE};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes, GetSystemTimes};

use super::Look;

/// A drive of the work, open for its counters alone: neither to read nor to write.
pub(super) struct Drive {
    pub(super) letter: Option<char>,
    /// The volume's own name: one drive can have several paths.
    pub(super) name: Vec<u16>,
    volume: Option<File>,
}

/// What a drive counted so far. Times in units of 100 ns.
#[derive(Clone, Copy, Debug)]
pub(super) struct DriveCounters {
    pub(super) read: u64,
    pub(super) written: u64,
    pub(super) idle: u64,
    /// When it was asked, by its own clock.
    pub(super) asked: u64,
}

fn ended(text: &[u16]) -> &[u16] {
    &text[..text.iter().position(|c| *c == 0).unwrap_or(text.len())]
}

impl Drive {
    /// The drive `folder` is on. `None`: Windows names none (a share).
    pub(super) fn of(folder: &Path) -> Option<Drive> {
        // Behind the links of the folder itself.
        let folder = std::fs::canonicalize(folder).ok()?;
        let path: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
        let mut mount = vec![0u16; path.len() + 8];
        let mut name = [0u16; 64];
        // SAFETY: terminated paths, and buffers of the lengths given.
        let found = unsafe {
            GetVolumePathNameW(path.as_ptr(), mount.as_mut_ptr(), mount.len() as u32) != 0
                && GetVolumeNameForVolumeMountPointW(mount.as_ptr(), name.as_mut_ptr(), name.len() as u32) != 0
        };
        if !found {
            return None;
        }
        let mount = String::from_utf16_lossy(ended(&mount));
        let letter = match mount.trim_start_matches(r"\\?\").as_bytes() {
            [letter, b':', b'\\'] => Some(char::from(letter.to_ascii_uppercase())),
            _ => None,
        };
        let name = ended(&name).to_vec();
        // Without its last `\` the name is the volume, not its first folder.
        let volume = String::from_utf16_lossy(&name);
        let volume = std::fs::OpenOptions::new().access_mode(0).share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE).open(volume.trim_end_matches('\\'));
        if let Err(error) = &volume {
            tracing::info!(%error, ?letter, "preparation: a drive's counters cannot be read: the page says that it is not measured");
        }
        Some(Drive { letter, name, volume: volume.ok() })
    }

    pub(super) fn counters(&self) -> Option<DriveCounters> {
        let volume = self.volume.as_ref()?;
        let mut out = DISK_PERFORMANCE::default();
        let mut len = 0;
        // SAFETY: an open volume and a structure of the length given.
        let ok = unsafe {
            DeviceIoControl(volume.as_raw_handle().cast(), IOCTL_DISK_PERFORMANCE, std::ptr::null(), 0, (&raw mut out).cast(), size_of::<DISK_PERFORMANCE>() as u32, &mut len, std::ptr::null_mut())
        };
        let count = |n: i64| u64::try_from(n).unwrap_or(0);
        (ok != 0).then(|| DriveCounters { read: count(out.BytesRead), written: count(out.BytesWritten), idle: count(out.IdleTime), asked: count(out.QueryTime) })
    }
}

fn time(t: FILETIME) -> u64 {
    u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime)
}

/// Every counter now.
pub(super) fn look(drives: &[Drive]) -> Option<Look> {
    let none = FILETIME::default();
    let (mut made, mut gone, mut kernel, mut user) = (none, none, none, none);
    let (mut idle, mut pc_kernel, mut pc_user) = (none, none, none);
    // SAFETY: this process's pseudo handle and seven outputs.
    let ok = unsafe { GetProcessTimes(GetCurrentProcess(), &mut made, &mut gone, &mut kernel, &mut user) != 0 && GetSystemTimes(&mut idle, &mut pc_kernel, &mut pc_user) != 0 };
    // The kernel's time of the whole PC has the idle time in it.
    ok.then(|| Look { at: Instant::now(), ours: time(kernel) + time(user), idle: time(idle), all: time(pc_kernel) + time(pc_user), drives: drives.iter().map(Drive::counters).collect() })
}
