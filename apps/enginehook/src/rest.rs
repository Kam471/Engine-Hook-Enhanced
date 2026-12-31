//! The files of the game that were taken out on purpose, for the start: they are not
//! missing, and the title gets what was kept of them
//! ([`enginehook_adapter::dstorage::rest`]). Nothing is kept of a file that is there:
//! that is written when the player asks to delete it, right before the deletion.

use std::path::Path;

use enginehook_adapter::dstorage::rest::gone;
use enginehook_adapter::dstorage::taken_out;
use enginehook_contract::refusal::{Refusal, stop};

/// Opens what is kept of every file that was taken out, for the title. Stops by name.
pub(crate) fn hold(assets: &Path, title_dir: &Path) {
    match taken_out::hold(assets, title_dir) {
        Ok(0) => {}
        Ok(files) => told!("originals      {files} files of the game were taken out: they are played from what was kept of them"),
        Err(refusal) => stop(taken_out::SEAM, refusal),
    }
}

/// The names of the files that were taken out on purpose: the start does not need them.
pub(crate) fn taken_out(assets: &Path, title_dir: &Path) -> Vec<String> {
    let names = |ext| gone::absent(assets, title_dir, ext).map(|gone| gone.into_iter().map(|original| original.relative));
    match names("rpf").and_then(|archives| Ok(archives.chain(names("ttpf")?).collect())) {
        Ok(names) => names,
        Err(refusal) => {
            tracing::warn!(refusal = refusal.name(), "which files were taken out cannot be read: each that is not there counts as missing");
            Vec::new()
        }
    }
}

/// The files of the game that are not there: those the build `image_hash` needs, and those
/// taken out on purpose. What only they could prove cannot be proved.
pub(crate) fn missing(assets: &Path, title_dir: &Path, image_hash: &str) -> Result<Vec<String>, Refusal> {
    let mut missing = crate::run::missing_files(title_dir, image_hash);
    for ext in ["rpf", "ttpf"] {
        for original in gone::absent(assets, title_dir, ext)? {
            if !missing.iter().any(|name| name.replace('/', "\\").eq_ignore_ascii_case(&original.relative)) {
                missing.push(original.relative);
            }
        }
    }
    Ok(missing)
}
