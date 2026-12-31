//! The originals that were taken out of the game's folder on purpose.
//!
//! One that is in this list and not in the folder counts for both conversions as
//! there and unchanged: its line stays in the stamps, its index is read from its
//! rest ([`super`]), and its entries stay. What would have to be made of its content
//! again cannot be: the conversion then stops before it writes anything, and names the
//! files to put back ([`needed`]). One that is in the list and in the folder is an
//! original like the others.
//!
//! Nothing writes the list yet but [`add`]'s tests: no file is offered for deletion.
//!
//! `assets/game/gone.list` and its copy: a line for each original, then the
//! checksum of what is above it. When neither is whole, every original that a rest
//! covers counts as listed: of those only the ones that are not in the folder matter, and
//! such a rest is enough to play.

use std::path::{Path, PathBuf};

use enginehook_contract::durable;
use enginehook_contract::refusal::Refusal;

use super::{IO, Original, Rest};

/// Files that were taken out are needed for a conversion.
pub const NEEDED: Refusal = Refusal::new("original-needed");
/// The title needs this original itself, or its rest is of another file.
pub const NOT_COVERED: Refusal = Refusal::new("original-not-covered");
pub const WRITE: Refusal = Refusal::new("original-list-write");

const FIRST: &str = "enginehook originals taken out 1\n";
const SUM: &str = "checksum ";

/// Starts the line that names the files to put back; the launcher shows it.
pub const NEEDED_LINE: &str = "Files of the game are needed again:";

fn copies(assets: &Path) -> [PathBuf; 2] {
    ["gone.list", "gone.list.copy"].map(|name| assets.join(enginehook_host::layout::RESTS).join(name))
}

/// The list as it is written (pure).
fn text(originals: &[Original]) -> String {
    let mut out = FIRST.to_owned();
    for o in originals {
        out.push_str(&format!("{:016x} {} {} {}\n", o.identity, o.size, o.written, o.relative));
    }
    let sum = blake3::hash(out.as_bytes()).to_hex();
    out.push_str(&format!("{SUM}{sum}\n"));
    out
}

/// The list of a text; `None`: it is not whole (pure).
fn parse(text: &str) -> Option<Vec<Original>> {
    let (lines, sum) = text.split_at(text.rfind(SUM)?);
    if sum.strip_prefix(SUM)?.strip_suffix('\n')? != blake3::hash(lines.as_bytes()).to_hex().as_str() {
        return None;
    }
    let original = |line: &str| {
        let mut words = line.splitn(4, ' ');
        let identity = u64::from_str_radix(words.next()?, 16).ok()?;
        let (size, written) = (words.next()?.parse().ok()?, words.next()?.parse().ok()?);
        Some(Original { relative: words.next()?.to_owned(), identity, size, written })
    };
    lines.strip_prefix(FIRST)?.lines().map(original).collect()
}

/// Every original in the list.
pub fn listed(assets: &Path) -> Result<Vec<Original>, Refusal> {
    let mut there = false;
    for copy in copies(assets) {
        match std::fs::read(&copy) {
            Ok(bytes) => {
                there = true;
                if let Some(originals) = std::str::from_utf8(&bytes).ok().and_then(parse) {
                    return Ok(originals);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(IO),
        }
    }
    if there { covered(assets) } else { Ok(Vec::new()) }
}

/// Every original that a rest in the folder covers.
fn covered(assets: &Path) -> Result<Vec<Original>, Refusal> {
    let rests = crate::dstorage::originals::files(&assets.join(enginehook_host::layout::RESTS), "rest")?;
    tracing::warn!(rests = rests.len(), "conversion: the list of the originals taken out is damaged; it is made again from what was kept of them");
    let heads = rests.iter().filter_map(|rest| super::head(rest).ok().flatten());
    Ok(heads.filter(|head| !head.whole).map(|head| head.original).collect())
}

/// Those with the extension `ext` that are in the list and not in the folder `title_dir`.
pub fn absent(assets: &Path, title_dir: &Path, ext: &str) -> Result<Vec<Original>, Refusal> {
    let mut originals = listed(assets)?;
    originals.retain(|o| {
        let path = title_dir.join(&o.relative);
        path.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext)) && !path.try_exists().unwrap_or(true)
    });
    Ok(originals)
}

/// Puts `original` in the list, before it is taken out: refused unless both copies of
/// its rest are whole and cover it.
pub fn add(assets: &Path, original: &Original) -> Result<(), Refusal> {
    for copy in original.copies(assets) {
        let head = Rest::open(&copy)?.head;
        if head.whole || head.original != *original {
            return Err(NOT_COVERED);
        }
    }
    rewrite(assets, original, true)
}

/// Takes the file of `original`'s name off the list: another file has it now.
pub(super) fn forget(assets: &Path, original: &Original) -> Result<(), Refusal> {
    if listed(assets)?.iter().any(|o| o.relative.eq_ignore_ascii_case(&original.relative)) { rewrite(assets, original, false) } else { Ok(()) }
}

fn rewrite(assets: &Path, original: &Original, with: bool) -> Result<(), Refusal> {
    let mut originals = listed(assets)?;
    originals.retain(|o| !o.relative.eq_ignore_ascii_case(&original.relative));
    originals.extend(with.then(|| original.clone()));
    originals.sort_by(|a, b| a.relative.cmp(&b.relative));
    // The reader takes the first whole one: this order never shows an older list
    // once this returned.
    copies(assets).iter().try_for_each(|copy| durable::replace_landed(&copy.with_extension("tmp"), copy, &[text(&originals).as_bytes()])).map_err(|_| WRITE)
}

/// What needs the `originals`, which are not there, stops: says which to put back.
pub fn needed(originals: &[Original]) -> Refusal {
    let names: Vec<&str> = originals.iter().map(|o| o.relative.as_str()).collect();
    tracing::warn!(refusal = NEEDED.name(), ?names, "originals that were taken out are needed again; nothing was changed");
    tracing::error!("{}", needed_text(originals));
    NEEDED
}

/// What to tell the player (pure): the first files, how many more, and the size of all.
fn needed_text(originals: &[Original]) -> String {
    const MOST: usize = 4;
    let first = originals.iter().take(MOST).map(|o| o.relative.as_str()).collect::<Vec<_>>().join(", ");
    let more = if originals.len() > MOST { format!(" and {} more", originals.len() - MOST) } else { String::new() };
    let bytes: u64 = originals.iter().map(|o| o.size).sum();
    format!("{NEEDED_LINE} {first}{more} ({:.1} GB). Put them back in the game folder, then start again. The converted files were not changed.", bytes as f64 / 1e9)
}

#[cfg(test)]
mod tests;
