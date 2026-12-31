//! A kind under another name, in another folder: its generations are renamed,
//! never copied. The caller holds the kind's lock and renames.

use std::fs;
use std::path::{Path, PathBuf};

use enginehook_contract::refusal::Refusal;

use super::{DOOMED, TAG, is_generation, order_path, recorded};
use crate::refusals::CACHE_IO;
use crate::sealed::write_sealed;

/// A kind's place: its folder and its name.
pub type Place<'a> = (&'a Path, &'a str);

/// `name`, a folder of the kind `old`, as one of the kind `new`.
fn under(old: &str, new: &str, name: &str) -> Option<String> {
    let kept = name.strip_suffix(DOOMED).unwrap_or(name);
    is_generation(old, kept).then(|| format!("{new}{}", &name[old.len()..]))
}

/// The folders of the kind at `old`, those of a removal in course too, each
/// with its path at `new`. Changes nothing.
pub fn renames((from, old): Place<'_>, (to, new): Place<'_>) -> Result<Vec<(PathBuf, PathBuf)>, Refusal> {
    let mut found = Vec::new();
    for entry in fs::read_dir(from).map_err(|_| CACHE_IO)? {
        let entry = entry.map_err(|_| CACHE_IO)?;
        if let Some(name) = entry.file_name().to_str().and_then(|name| under(old, new, name)) {
            found.push((entry.path(), to.join(name)));
        }
    }
    found.sort();
    Ok(found)
}

/// Writes the order of use of the kind at `old` for the kind at `new`, whose
/// folders are there already, and deletes the old record. An order that `new`
/// has stays.
pub fn rename_order((from, old): Place<'_>, (to, new): Place<'_>) -> Result<(), Refusal> {
    let path = order_path(from, old);
    if !path.exists() {
        return Ok(());
    }
    let names: Vec<String> = recorded(from, old)?.iter().filter_map(|name| under(old, new, name)).collect();
    if !names.is_empty() && !order_path(to, new).exists() {
        write_sealed(&order_path(to, new), TAG, names.join("\n").as_bytes())?;
    }
    fs::remove_file(path).map_err(|_| CACHE_IO)
}
