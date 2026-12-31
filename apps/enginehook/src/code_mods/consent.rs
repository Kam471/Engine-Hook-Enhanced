//! What the player allowed: whether mods with their own code are on at all, and
//! the files that were confirmed, each by name and SHA-256.
//!
//! The list is a file of its own in the data folder, outside the mods folder,
//! sealed by Windows for this user on this PC (`CryptProtectData`). A list that
//! came with a mod, from another PC or out of a text editor does not open, and
//! a list that does not open allows nothing. It cannot keep out code that
//! already runs as the player: that code can do whatever the player can.

use std::collections::BTreeMap;
use std::path::Path;

use enginehook_host::layout::CODE_MODS;
use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData};

const HEAD: &str = "enginehook-code-mods 1";
/// Ties the seal to this use: a sealed file of another program is none of ours.
const USE: &[u8] = b"EngineHook: mods with their own code, 1";
/// No list is this long: a larger file is not read.
const MOST_BYTES: u64 = 1 << 20;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Consent {
    pub on: bool,
    /// File name to SHA-256. Windows takes a name in any case for the same.
    files: BTreeMap<String, String>,
}

fn key(name: &str) -> String {
    name.to_lowercase()
}

impl Consent {
    /// Whether the player ever allowed a file of this name.
    pub fn knows(&self, name: &str) -> bool {
        self.files.contains_key(&key(name))
    }

    pub fn allows(&self, name: &str, hash: &str) -> bool {
        self.files.get(&key(name)).is_some_and(|known| known == hash)
    }

    pub fn allow(&mut self, name: &str, hash: &str) {
        self.files.insert(key(name), hash.to_owned());
    }

    pub fn forbid(&mut self, name: &str) {
        self.files.remove(&key(name));
    }

    /// The list of `data_dir`. No file: nothing was ever allowed.
    pub fn read(data_dir: &Path) -> Result<Consent, String> {
        let path = data_dir.join(CODE_MODS);
        let len = match std::fs::symlink_metadata(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Consent::default()),
            Err(e) => return Err(e.to_string()),
            Ok(meta) if !meta.is_file() => return Err("it is not a file".to_owned()),
            Ok(meta) => meta.len(),
        };
        if len > MOST_BYTES {
            return Err("it is too large".to_owned());
        }
        let sealed = std::fs::read(&path).map_err(|e| e.to_string())?;
        let text = String::from_utf8(sealed_by_windows(&sealed, false, 0)?).map_err(|e| e.to_string())?;
        Consent::parse(&text).ok_or_else(|| "it is damaged".to_owned())
    }

    pub fn save(&self, data_dir: &Path) -> Result<(), String> {
        let sealed = sealed_by_windows(self.text().as_bytes(), true, whose_key())?;
        enginehook_contract::durable::save(&data_dir.join(CODE_MODS), sealed).map_err(|e| e.to_string())
    }

    fn text(&self) -> String {
        let files = self.files.iter().map(|(name, hash)| format!("file {hash} {name}\n"));
        format!("{HEAD}\non {}\n{}", u8::from(self.on), files.collect::<String>())
    }

    /// The whole text or nothing: a line that is not understood spoils it.
    fn parse(text: &str) -> Option<Consent> {
        let mut lines = text.lines();
        if lines.next()? != HEAD {
            return None;
        }
        let on = match lines.next()? {
            "on 1" => true,
            "on 0" => false,
            _ => return None,
        };
        let mut files = BTreeMap::new();
        for line in lines {
            let (hash, name) = line.strip_prefix("file ")?.split_once(' ')?;
            if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) || name.is_empty() {
                return None;
            }
            files.insert(name.to_owned(), hash.to_owned());
        }
        Some(Consent { on, files })
    }
}

/// Whose key seals the list: the user's own.
#[cfg(not(test))]
fn whose_key() -> u32 {
    0
}
#[cfg(test)]
use super::tests::whose_key;

/// Seals `bytes` on this PC with the key of `whose` (0: this Windows user), or
/// opens what was sealed: the seal itself says whose key it takes.
pub(super) fn sealed_by_windows(bytes: &[u8], seal: bool, whose: u32) -> Result<Vec<u8>, String> {
    let blob = |bytes: &[u8]| CRYPT_INTEGER_BLOB { cbData: bytes.len() as u32, pbData: bytes.as_ptr().cast_mut() };
    let (input, entropy) = (blob(bytes), blob(USE));
    let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
    let (none, no_prompt) = (std::ptr::null(), std::ptr::null());
    // SAFETY: the two inputs outlive the call, which only reads them; the
    // output is Windows' own allocation, copied and freed once.
    unsafe {
        let done = if seal {
            CryptProtectData(&input, none, &entropy, std::ptr::null(), no_prompt, CRYPTPROTECT_UI_FORBIDDEN | whose, &mut out)
        } else {
            CryptUnprotectData(&input, std::ptr::null_mut(), &entropy, std::ptr::null(), no_prompt, CRYPTPROTECT_UI_FORBIDDEN, &mut out)
        };
        if done == 0 || out.pbData.is_null() {
            return Err(format!("Windows did not {} it: {}", if seal { "seal" } else { "open" }, std::io::Error::last_os_error()));
        }
        let bytes = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData.cast());
        Ok(bytes)
    }
}
