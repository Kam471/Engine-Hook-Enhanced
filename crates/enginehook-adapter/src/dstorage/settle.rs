//! Whose the data in a store's folder is, when its manifests, its name and its
//! stamp do not say: a sample of its
//! entries is compared with the game's own files, by [`super::piece_store::settle`]
//! and [`super::texture_store::settle`]. Here is what follows from it.

use std::path::Path;

use enginehook_cache::{GDeflate, Level, Unnamed};
use enginehook_contract::refusal::Refusal;

/// The entries of each kind compared, all of them when there are fewer. A store
/// with a share `p` of wrong ones passes with `(1 - p)^256`: above 1.2 % it is found
/// out in 95 of 100 cases, and another version changes every entry of a kind.
pub(in crate::dstorage) const SAMPLE: usize = 256;

/// The data is not proven ours and files of the game are missing: they may be what
/// would prove it. Nothing was changed.
pub const ORIGINALS_MISSING: Refusal = Refusal::new("stored-originals-missing");
/// No piece of the sample could be unpacked from the game's own files.
pub const ORIGINALS_DAMAGED: Refusal = Refusal::new("stored-originals-damaged");

/// Starts the line that names the missing files; the launcher shows it.
pub const MISSING: &str = "Files of the game are missing:";

/// What to tell the player (pure): the first files, and how many more.
fn missing_text(missing: &[String]) -> String {
    const MOST: usize = 4;
    let more = match missing.len() {
        n if n > MOST => format!(" and {} more", n - MOST),
        _ => String::new(),
    };
    let first = missing.iter().take(MOST).map(String::as_str).collect::<Vec<_>>().join(", ");
    format!("{MISSING} {first}{more}. Put them back, or choose the folder of a whole copy of the game. The converted files were not changed.")
}

/// How it ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settled {
    /// The folder says whose it is, or there is none: nothing was asked.
    Known,
    /// The data is this version's: the conversion goes on where it was.
    Ours,
    /// It is of no use: the kind is converted again.
    Again,
}

/// What a sample found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::dstorage) struct Sample {
    /// Entries equal to what the conversion makes of the game's files.
    pub same: usize,
    /// Entries that differ from their checksum: damage says nothing of the version.
    pub damaged: usize,
    /// Pieces of the game's files that do not unpack: nothing to compare with.
    pub unpacked_not: usize,
    /// Why the data is another version's.
    pub other: Option<&'static str>,
}

/// Ends `found` by what the `sample` of it says. `missing`: the files of the game
/// that are not there.
pub(in crate::dstorage) fn end(found: Unnamed, sample: &Sample, missing: &[String]) -> Result<Settled, Refusal> {
    let folder = found.dir().display().to_string();
    if sample.other.is_none() && sample.same > 0 {
        found.name(sample.damaged > 0)?;
        tracing::warn!(folder, ?sample, "conversion: a store had lost what says whose it is; a sample of it equals the game's files, it stays in use");
        return Ok(Settled::Ours);
    }
    if !missing.is_empty() {
        tracing::warn!(refusal = ORIGINALS_MISSING.name(), folder, ?sample, ?missing, "conversion: a store had lost what says whose it is, and not all of the game is there to find it out");
        tracing::error!("{}", missing_text(missing));
        return Err(ORIGINALS_MISSING);
    }
    if sample.other.is_none() && sample.unpacked_not > 0 {
        tracing::error!(refusal = ORIGINALS_DAMAGED.name(), folder, ?sample, "conversion: nothing of the game's files that a store was to be compared with unpacks");
        return Err(ORIGINALS_DAMAGED);
    }
    found.set_aside()?;
    tracing::warn!(folder, ?sample, "conversion: a store had lost what says whose it is, and its data is of no use to this version; it is converted again");
    Ok(Settled::Again)
}

/// At most `most` places of `len`, evenly spread, the first and the last among them
/// (pure).
pub(in crate::dstorage) fn spread(len: usize, most: usize) -> impl Iterator<Item = usize> {
    let n = len.min(most);
    (0..n).map(move |i| if n > 1 { i * (len - 1) / (n - 1) } else { 0 })
}

/// The codec of the entries the card unpacks, loaded at the first of them; `dll_dir`
/// holds `dstorage.dll`.
pub(in crate::dstorage) fn gdeflate_of<'a>(codec: &'a mut Option<GDeflate>, dll_dir: &Path) -> Result<&'a GDeflate, Refusal> {
    match codec {
        Some(codec) => Ok(codec),
        None => Ok(codec.insert(GDeflate::load(dll_dir, 1, Level::Default)?)),
    }
}

#[cfg(test)]
mod tests;
