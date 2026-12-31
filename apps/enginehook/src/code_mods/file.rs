//! One file with code, held open: from its check to its load nobody can write,
//! replace, rename or delete it, so the bytes that were hashed are the bytes
//! that run.

use std::fs::File;
use std::io::Read as _;
use std::os::windows::fs::{MetadataExt as _, OpenOptionsExt as _};
use std::os::windows::io::AsRawHandle as _;
use std::path::{Path, PathBuf};

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_SHARING_VIOLATION};
use windows_sys::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TokenElevationType, TokenElevationTypeFull};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    GetFinalPathNameByHandleW,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// Larger than any mod's code; the whole file is read.
const MOST_BYTES: u64 = 256 << 20;
/// Windows' own limit for a library's path without the long form, which mods
/// that ask for their own path do not expect.
const MOST_PATH: usize = 259;

pub(crate) struct Held {
    pub name: String,
    /// SHA-256, in small hexadecimal letters.
    pub hash: String,
    pub size: u64,
    /// The whole path, with no link in it.
    pub path: PathBuf,
    pub(super) open: File,
}

/// Whether a file of this name is taken for code.
pub(crate) fn is_code(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [".dll", ".asi"].iter().any(|end| lower.len() > end.len() && lower.ends_with(end))
}

/// A letter that shows nothing or turns the others round: a name with one is
/// not the name the player reads.
fn hides(c: char) -> bool {
    c.is_control() || matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}')
}

/// Where the open file or folder really is, links followed.
fn place_of(open: &File) -> Option<String> {
    let mut path = vec![0u16; 1024];
    loop {
        // SAFETY: an open handle and a buffer of the length given.
        let len = unsafe { GetFinalPathNameByHandleW(open.as_raw_handle(), path.as_mut_ptr(), path.len() as u32, 0) } as usize;
        match len {
            0 => return None,
            len if len < path.len() => return String::from_utf16(&path[..len]).ok(),
            len => path.resize(len + 1, 0),
        }
    }
}

/// Opens the file `name` right in `mods_dir` for good, or says why it is not
/// one that can be loaded.
pub(crate) fn hold(mods_dir: &Path, name: &str) -> Result<Held, String> {
    if name.chars().any(hides) {
        return Err("its name holds hidden characters".to_owned());
    }
    if !is_code(name) || name.contains(['/', '\\', ':']) {
        return Err("it is not a .dll or .asi file of the mods folder".to_owned());
    }
    let folder = File::options()
        .read(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
        .open(mods_dir)
        .map_err(|e| format!("the mods folder cannot be opened ({e})"))?;
    let open = File::options().read(true).share_mode(FILE_SHARE_READ).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT).open(mods_dir.join(name));
    let mut open = open.map_err(|e| match e.raw_os_error() {
        Some(code) if code.cast_unsigned() == ERROR_SHARING_VIOLATION => "another program has it open".to_owned(),
        _ => format!("it cannot be opened ({e})"),
    })?;
    let meta = open.metadata().map_err(|e| format!("it cannot be read ({e})"))?;
    if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err("it is a link to another place".to_owned());
    }
    if !meta.is_file() {
        return Err("it is not a file".to_owned());
    }
    if meta.len() > MOST_BYTES {
        return Err("it is too large".to_owned());
    }
    let (Some(inside), Some(place)) = (place_of(&folder), place_of(&open)) else {
        return Err("Windows does not say where it lies".to_owned());
    };
    if place.strip_prefix(&inside).and_then(|rest| rest.strip_prefix('\\')).is_none_or(|rest| !rest.eq_ignore_ascii_case(name) && rest.to_lowercase() != name.to_lowercase()) {
        return Err("it lies in another place than the mods folder".to_owned());
    }
    // `\\?\UNC\` and folders without a drive letter: the lock on the file
    // would be another computer's word.
    let path = place.strip_prefix(r"\\?\").filter(|path| path.as_bytes().get(1) == Some(&b':'));
    let Some(path) = path else { return Err("the mods folder is on another computer".to_owned()) };
    if path.encode_utf16().count() > MOST_PATH {
        return Err("the path of the mods folder is too long".to_owned());
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    open.read_to_end(&mut bytes).map_err(|e| format!("it cannot be read ({e})"))?;
    if !is_library(&bytes) {
        return Err("it is not a library for 64-bit Windows".to_owned());
    }
    let hash = sha256(&bytes).ok_or("Windows could not make its SHA-256")?;
    Ok(Held { name: name.to_owned(), hash, size: bytes.len() as u64, path: path.into(), open })
}

/// Whether the file's headers are those of a 64-bit x86 library. Only that:
/// Windows checks the rest. Every offset is the file's own and is not trusted.
fn is_library(bytes: &[u8]) -> bool {
    let word = |at: usize| bytes.get(at..at.checked_add(2)?).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let headers = || {
        let pe = usize::from(word(0x3c)?) | usize::from(word(0x3e)?) << 16;
        let signed = word(0)? == 0x5a4d && word(pe)? == 0x4550 && word(pe.checked_add(2)?)? == 0;
        let (machine, flags, magic) = (word(pe + 4)?, word(pe + 22)?, word(pe + 24)?);
        Some(signed && machine == 0x8664 && flags & 0x2000 != 0 && magic == 0x20b)
    };
    headers().unwrap_or(false)
}

fn sha256(bytes: &[u8]) -> Option<String> {
    let mut hash = [0u8; 32];
    // SAFETY: Windows' own handle for the algorithm, no secret, and two
    // buffers of the lengths given.
    let status = unsafe {
        BCryptHash(BCRYPT_SHA256_ALG_HANDLE, std::ptr::null(), 0, bytes.as_ptr(), u32::try_from(bytes.len()).ok()?, hash.as_mut_ptr(), hash.len() as u32)
    };
    (status == 0).then(|| hash.iter().map(|b| format!("{b:02x}")).collect())
}

/// Whether the player started this program "as administrator". With Windows'
/// question (UAC) turned off there is no such difference, and the answer is no.
pub(crate) fn is_elevated() -> bool {
    let (mut token, mut kind, mut len) = (std::ptr::null_mut(), 0i32, 0u32);
    // SAFETY: this process's token, closed below; the buffer is an `i32`, as
    // this class of information is.
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let known = GetTokenInformation(token, TokenElevationType, (&raw mut kind).cast(), size_of::<i32>() as u32, &mut len) != 0;
        CloseHandle(token);
        known && kind == TokenElevationTypeFull
    }
}
