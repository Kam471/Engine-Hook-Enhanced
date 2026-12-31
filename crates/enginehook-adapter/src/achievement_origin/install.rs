//! Site row and installation of the achievement origin seam: the row is
//! compared with the loaded image before the write.

use enginehook_contract::refusal::Refusal;
use enginehook_seam::install::{self, Names};
use enginehook_seam::jump_stub;
use enginehook_seam::sitetable::{ImageIdentity, SiteEntry, SiteTable};

use super::{FIRST, SEAM, stub};

const TABLE: &str = include_str!("../../sites/achievement-origin.toml");

const BAD_TABLE: Refusal = Refusal::new("achievement-origin-site-table");
const BAD_IMAGE: Refusal = Refusal::new("achievement-origin-image-mismatch");
const BAD_ROW: Refusal = Refusal::new("achievement-origin-site-row");
const BAD_BYTES: Refusal = Refusal::new("achievement-origin-site-bytes");
const PATCH_FAILED: Refusal = Refusal::new("achievement-origin-patch-failed");
const REFUSALS: Names = Names { image: BAD_IMAGE, row: BAD_ROW, bytes: BAD_BYTES };

/// The two instructions the stub was written for.
const DISPLACED: [u8; 9] = [0xC6, 0x47, 0x22, 0x00, 0x48, 0x8D, 0x5C, 0x24, 0x28];

pub struct Row<'a> {
    pub(super) rva: usize,
    pub(super) bytes: &'a [u8],
}

pub(super) fn decode(entry: &SiteEntry) -> Result<Row<'_>, Refusal> {
    entry.verify().map_err(|_| BAD_ROW)?;
    let rva = entry.rva.and_then(|rva| usize::try_from(rva).ok()).ok_or(BAD_ROW)?;
    let form = entry.fields.get("form").and_then(|f| f.as_str());
    if entry.name != "evaluate" || form != Some("stub") || entry.bytes != DISPLACED {
        return Err(BAD_ROW);
    }
    Ok(Row { rva, bytes: &entry.bytes })
}

/// Installs the seam on the image loaded at `image_base`, whose measured
/// identity is `observed`.
pub fn install(image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    install_table(&SiteTable::parse(TABLE).map_err(|_| BAD_TABLE)?, image_base, observed)
}

/// [`install`] over a given table.
pub(super) fn install_table(table: &SiteTable, image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let rows = install::rows(table, observed, &[SEAM], REFUSALS, decode)?;
    let [row] = rows.as_slice() else { return Err(BAD_ROW) };
    // SAFETY: a caller-supplied loaded image; the window is the row's bytes.
    unsafe { install::live(image_base, [(row.rva, row.bytes)], REFUSALS) }?;
    let at = image_base + row.rva;
    let stub = stub(FIRST.as_ptr() as usize, row.bytes, at + row.bytes.len());
    // SAFETY: the bytes just compared, whole instructions entered only at the
    // first; the stub does what they do and touches nothing the title still
    // needs; the title has not started (the patch writer refuses otherwise).
    unsafe { jump_stub(at, row.bytes, &stub) }.map(drop).map_err(|_| PATCH_FAILED)
}

/// Offline audit of the compiled-in row against `image` (read-only).
pub fn audit(image: &[u8], observed: &ImageIdentity) -> crate::audit::Audit {
    let Ok(table) = SiteTable::parse(TABLE) else {
        return crate::audit::Audit::refused("achievement-origin", BAD_TABLE);
    };
    crate::audit::run(
        "achievement-origin",
        &table,
        image,
        observed,
        &[SEAM],
        REFUSALS,
        decode,
        |row| (row.rva, row.bytes.len(), true),
        |rows| if rows.len() == 1 { Ok(()) } else { Err(BAD_ROW) },
    )
}
