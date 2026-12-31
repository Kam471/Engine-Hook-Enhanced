//! Site rows and installation: every row is compared with the loaded image
//! before the first write.

use std::sync::atomic::AtomicUsize;

use enginehook_contract::refusal::Refusal;
use enginehook_seam::{call_site, call_target, detour};
use enginehook_seam::install::{self, Names};
use enginehook_seam::sitetable::{ImageIdentity, SiteEntry, SiteTable};

use super::{SEAM, grain};

const ROWS: &str = include_str!("../../sites/streets.toml");

const BAD_TABLE: Refusal = Refusal::new("streets-site-table");
const BAD_IMAGE: Refusal = Refusal::new("streets-image-mismatch");
const BAD_ROW: Refusal = Refusal::new("streets-site-row");
const BAD_BYTES: Refusal = Refusal::new("streets-site-bytes");
const PATCH_FAILED: Refusal = Refusal::new("streets-patch-failed");
const REFUSALS: Names = Names { image: BAD_IMAGE, row: BAD_ROW, bytes: BAD_BYTES };

/// The functions one of ours goes before, by the name of their row: ours, and
/// where the title's is kept.
fn hook(name: &str) -> Option<(usize, &'static AtomicUsize)> {
    Some(match name {
        "people_at_once" => (super::people_at_once as *const () as usize, &super::PEOPLE_AT_ONCE),
        "people" => (super::people as *const () as usize, &super::PEOPLE_THERE),
        "people_busy" => (super::people_busy as *const () as usize, &super::PEOPLE_BUSY),
        "cars" => (super::cars as *const () as usize, &super::CARS_THERE),
        "cars_parked" => (super::cars_parked as *const () as usize, &super::CARS_PARKED),
        "car_detail" => (super::car_detail as *const () as usize, &super::CAR_DETAIL),
        "overlay" => (grain::overlay as *const () as usize, &grain::TITLES_OVERLAY),
        _ => return None,
    })
}

/// How many functions [`hook`] knows.
const HOOKS: usize = 7;
/// The call that comes to [`grain`].
const CALL: &str = "picture_settings";

#[derive(Debug)]
pub struct Row<'a> {
    pub(super) name: &'a str,
    pub(super) rva: usize,
    pub(super) bytes: &'a [u8],
    /// Where in the bytes an address relative to the instruction is.
    pub(super) relative: Option<usize>,
    /// Of the call: where it goes (RVA).
    pub(super) to: Option<usize>,
}

pub(super) fn decode(entry: &SiteEntry) -> Result<Row<'_>, Refusal> {
    entry.verify().map_err(|_| BAD_ROW)?;
    let rva = entry.rva.and_then(|rva| usize::try_from(rva).ok()).ok_or(BAD_ROW)?;
    let number = |key: &str| entry.fields.get(key).and_then(|f| f.as_int()).and_then(|v| usize::try_from(v).ok());
    let bytes = &entry.bytes[..];
    let form = entry.fields.get("form").and_then(|f| f.as_str());
    if form == Some("call") && entry.name == CALL && bytes.len() == 5 {
        let to = number("target_rva").filter(|&to| call_target(rva, bytes) == Some(to)).ok_or(BAD_ROW)?;
        return Ok(Row { name: &entry.name, rva, bytes, relative: None, to: Some(to) });
    }
    let relative = number("relative");
    let whole = form == Some("detour") && hook(&entry.name).is_some();
    if !whole || bytes.len() < 5 || relative.is_some_and(|at| at + 4 > bytes.len()) {
        return Err(BAD_ROW);
    }
    Ok(Row { name: &entry.name, rva, bytes, relative, to: None })
}

/// Every place once.
pub(super) fn shape(rows: &[Row<'_>]) -> Result<(), Refusal> {
    let mut names: Vec<&str> = rows.iter().map(|row| row.name).collect();
    names.sort_unstable();
    names.dedup();
    if rows.len() == HOOKS + 1 && names.len() == rows.len() && rows.iter().filter(|row| row.to.is_some()).count() == 1 { Ok(()) } else { Err(BAD_ROW) }
}

/// Installs the seam on the image loaded at `image_base`, whose measured
/// identity is `observed`. The settings are read as the game runs.
pub fn install(image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let table = SiteTable::parse(ROWS).map_err(|_| BAD_TABLE)?;
    install_table(&table, image_base, observed)
}

/// [`install`] over a given table: every check before the first write. A
/// function of ours that is in place when a later write fails stays: it only
/// multiplies by the player's number.
pub fn install_table(table: &SiteTable, image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let rows: Vec<Row<'_>> = install::rows(table, observed, &[SEAM], REFUSALS, decode)?;
    shape(&rows)?;
    // SAFETY: a caller-supplied loaded image; the window is the row's bytes.
    unsafe { install::live(image_base, rows.iter().map(|row| (row.rva, row.bytes)), REFUSALS) }?;
    rows.iter().try_for_each(|row| {
        if let Some(to) = row.to {
            grain::begin(image_base, image_base + to);
            let call: &[u8; 5] = row.bytes.try_into().map_err(|_| BAD_ROW)?;
            // SAFETY: a direct call, just compared; ours passes everything on to the
            // function it went to; the title has not started.
            return unsafe { call_site(image_base + row.rva, call, grain::picture_settings as *const () as usize) }.map_err(|_| PATCH_FAILED);
        }
        let (ours, titles) = hook(row.name).ok_or(BAD_ROW)?;
        // SAFETY: the start of a function, whole instructions no branch goes
        // to, just compared; ours passes everything on; the title has not
        // started.
        unsafe { detour(image_base + row.rva, row.bytes, row.relative.as_slice(), ours, titles) }.map_err(|_| PATCH_FAILED)
    })
}

/// Offline audit of the compiled-in rows against `image` (read-only).
pub fn audit(image: &[u8], observed: &ImageIdentity) -> crate::audit::Audit {
    let Ok(table) = SiteTable::parse(ROWS) else {
        return crate::audit::Audit::refused("streets", BAD_TABLE);
    };
    crate::audit::run("streets", &table, image, observed, &[SEAM], REFUSALS, decode, |row| (row.rva, row.bytes.len(), true), shape)
}
