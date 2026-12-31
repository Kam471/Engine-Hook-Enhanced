//! The game's own files under its folder, as both conversions read them
//! ([`super::texture_store::walk::stores`],
//! [`super::piece_store::convert::archives`]).
//!
//! Links count as what they lead to: the title opens a path, and Windows
//! follows links on the way, so a file on another disk behind a symbolic link
//! or a junction is a file of the game under the name it has here. Its
//! identity takes this name too, and the size and write time of the file
//! itself (`stored::file_identity_under`): play computes the same.
//!
//! A directory entry that is a link answers neither `is_dir` nor `is_file`
//! (Rust's `FileType` of a symbolic link or junction). Left out silently, its
//! files would be missing in play; so what a link leads to is asked, and one
//! that leads nowhere or back into itself is refused by name.

use std::path::{Path, PathBuf};

use enginehook_contract::refusal::Refusal;

/// A link in the game's folder leads to nothing that can be read.
pub const LINK_DEAD: Refusal = Refusal::new("game-file-link-dead");
/// A link in the game's folder leads to a folder it is in.
pub const LINK_CYCLE: Refusal = Refusal::new("game-file-link-cycle");

/// A folder to read: its path under the game's folder, and the real folders
/// from the game's down to it.
struct Dir {
    path: PathBuf,
    real: Vec<PathBuf>,
    linked: bool,
}

/// Every file under `root` with the extension `ext` (any case, any depth,
/// links followed), under the path it has there, sorted. A plain folder that
/// cannot be read is left out.
pub fn files(root: &Path, ext: &str) -> Result<Vec<PathBuf>, Refusal> {
    let ours = |p: &Path| p.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext));
    let mut out = Vec::new();
    let top = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut dirs = vec![Dir { path: root.to_path_buf(), real: vec![top], linked: false }];
    while let Some(dir) = dirs.pop() {
        let entries = match std::fs::read_dir(&dir.path) {
            Ok(entries) => entries,
            Err(e) if dir.linked => return Err(refused(LINK_DEAD, &dir.path, &e.to_string())),
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() {
                let mut real = dir.real.clone();
                real.extend(dir.real.last().map(|r| r.join(entry.file_name())));
                dirs.push(Dir { path, real, linked: false });
            } else if kind.is_file() {
                if ours(&path) {
                    out.push(path);
                }
            } else {
                match std::fs::metadata(&path) {
                    Ok(m) if m.is_dir() => dirs.push(through(&dir, path)?),
                    Ok(_) if ours(&path) => out.push(path),
                    Ok(_) => {}
                    // A dead link to some other file is no business of ours; one
                    // to a folder may have held anything.
                    Err(e) if ours(&path) || leads_to_folder(kind) => return Err(refused(LINK_DEAD, &path, &e.to_string())),
                    Err(_) => {}
                }
            }
        }
    }
    out.sort();
    Ok(out)
}

/// The folder behind the link `path` of `dir`. One that holds a folder we are
/// in would be read for ever.
fn through(dir: &Dir, path: PathBuf) -> Result<Dir, Refusal> {
    let target = path.canonicalize().map_err(|e| refused(LINK_DEAD, &path, &e.to_string()))?;
    if dir.real.iter().any(|r| r.starts_with(&target)) {
        return Err(refused(LINK_CYCLE, &path, &format!("it leads to {}", target.display())));
    }
    let mut real = dir.real.clone();
    real.push(target);
    Ok(Dir { path, real, linked: true })
}

#[cfg(windows)]
fn leads_to_folder(kind: std::fs::FileType) -> bool {
    use std::os::windows::fs::FileTypeExt as _;
    kind.is_symlink_dir()
}

#[cfg(not(windows))]
fn leads_to_folder(_: std::fs::FileType) -> bool {
    false
}

fn refused(refusal: Refusal, link: &Path, why: &str) -> Refusal {
    tracing::error!(refusal = refusal.name(), "A link in the game's folder cannot be used: {} ({why}). Make it again or put the files back.", link.display());
    refusal
}

#[cfg(test)]
mod tests;
