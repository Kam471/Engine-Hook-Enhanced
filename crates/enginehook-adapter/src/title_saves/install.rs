//! Site rows and installation of the title's saves: every row is compared
//! with the loaded image before the first write.

use std::sync::atomic::Ordering;

use enginehook_contract::refusal::Refusal;
use enginehook_seam::detour;
use enginehook_seam::install::{self, Names};
use enginehook_seam::sitetable::{ImageIdentity, SiteEntry, SiteTable};

use super::{ASKS, QUEUE, SEAM, queue_asked};

const ROWS: &str = include_str!("../../sites/title-saves.toml");

const BAD_TABLE: Refusal = Refusal::new("title-saves-site-table");
const BAD_IMAGE: Refusal = Refusal::new("title-saves-image-mismatch");
const BAD_ROW: Refusal = Refusal::new("title-saves-site-row");
const BAD_BYTES: Refusal = Refusal::new("title-saves-site-bytes");
const PATCH_FAILED: Refusal = Refusal::new("title-saves-patch-failed");
const REFUSALS: Names = Names { image: BAD_IMAGE, row: BAD_ROW, bytes: BAD_BYTES };

/// The rows in their order, and whether each is written.
const NAMES: [(&str, &str, bool); 3] = [("queue_asked", "detour", true), ("autosave", "read", false), ("saving", "read", false)];

/// Where the first instruction of `queue_asked` has its RIP-relative operand:
/// `cmp dword ptr [rip+d], imm8`.
const QUEUE_RIP: usize = 2;

#[derive(Clone, Copy, Debug)]
pub(super) struct Row<'a> {
    name: &'a str,
    rva: usize,
    bytes: &'a [u8],
    written: bool,
}

pub(super) fn decode(entry: &SiteEntry) -> Result<Row<'_>, Refusal> {
    entry.verify().map_err(|_| BAD_ROW)?;
    let rva = entry.rva.and_then(|rva| usize::try_from(rva).ok()).ok_or(BAD_ROW)?;
    let form = entry.fields.get("form").and_then(|f| f.as_str());
    let (_, _, written) = NAMES.iter().find(|(name, stated, _)| *name == entry.name && Some(*stated) == form).ok_or(BAD_ROW)?;
    Ok(Row { name: &entry.name, rva, bytes: &entry.bytes, written: *written })
}

pub(super) fn shape<'a>(rows: &[Row<'a>]) -> Result<[Row<'a>; 3], Refusal> {
    let rows: [Row<'a>; 3] = rows.try_into().map_err(|_| BAD_ROW)?;
    if rows.iter().zip(NAMES).all(|(row, (name, _, _))| row.name == name) { Ok(rows) } else { Err(BAD_ROW) }
}

/// Installs the seam on the image loaded at `image_base`, whose measured
/// identity is `observed`.
pub fn install(image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let table = SiteTable::parse(ROWS).map_err(|_| BAD_TABLE)?;
    install_table(&table, image_base, observed)
}

/// [`install`] over a given table: every check before the first write.
pub(super) fn install_table(table: &SiteTable, image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let rows: Vec<Row<'_>> = install::rows(table, observed, &[SEAM], REFUSALS, decode)?;
    let rows @ [queue, asks @ ..] = shape(&rows)?;
    // SAFETY: a caller-supplied loaded image; the window is the row's bytes.
    unsafe { install::live(image_base, rows.iter().map(|row| (row.rva, row.bytes)), REFUSALS) }?;
    for (slot, ask) in ASKS.iter().zip(asks) {
        slot.store(image_base + ask.rva, Ordering::Release);
    }
    // SAFETY: the function's first bytes, just compared: one whole instruction, its operand's place
    // stated, that no branch enters elsewhere; the hook has its signature; the title has not started
    // (the writer refuses otherwise).
    unsafe { detour(image_base + queue.rva, queue.bytes, &[QUEUE_RIP], queue_asked as *const () as usize, &QUEUE) }.map_err(|_| PATCH_FAILED)
}

/// Offline audit of the compiled-in rows against `image` (read-only).
pub fn audit(image: &[u8], observed: &ImageIdentity) -> crate::audit::Audit {
    let Ok(table) = SiteTable::parse(ROWS) else {
        return crate::audit::Audit::refused("title-saves", BAD_TABLE);
    };
    crate::audit::run("title-saves", &table, image, observed, &[SEAM], REFUSALS, decode, |row| (row.rva, row.bytes.len(), row.written), |rows| shape(rows).map(drop))
}
