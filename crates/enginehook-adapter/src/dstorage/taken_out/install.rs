//! Site rows and installation of `content/taken-out-files`: every row is compared
//! with the loaded image before the first write.

use std::sync::atomic::Ordering;

use enginehook_contract::refusal::Refusal;
use enginehook_seam::detour;
use enginehook_seam::install::{self, Names};
use enginehook_seam::sitetable::{ImageIdentity, SiteEntry, SiteTable};

use super::{ALLOC, OPEN, READ, SEAM};

const ROWS: &str = include_str!("../../../sites/taken-out.toml");

const BAD_TABLE: Refusal = Refusal::new("taken-out-site-table");
const BAD_IMAGE: Refusal = Refusal::new("taken-out-image-mismatch");
const BAD_ROW: Refusal = Refusal::new("taken-out-site-row");
const BAD_BYTES: Refusal = Refusal::new("taken-out-site-bytes");
const PATCH_FAILED: Refusal = Refusal::new("taken-out-patch-failed");
const REFUSALS: Names = Names { image: BAD_IMAGE, row: BAD_ROW, bytes: BAD_BYTES };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    /// The constructor of the title's file object goes through our hook.
    Open,
    /// So does its plain read of a file.
    Read,
    /// The title's allocator, which the hook calls.
    Alloc,
}

#[derive(Debug)]
pub struct Row<'a> {
    pub rva: usize,
    pub bytes: &'a [u8],
    pub site: Site,
}

pub fn decode(entry: &SiteEntry) -> Result<Row<'_>, Refusal> {
    entry.verify().map_err(|_| BAD_ROW)?;
    let rva = entry.rva.and_then(|rva| usize::try_from(rva).ok()).ok_or(BAD_ROW)?;
    let form = entry.fields.get("form").and_then(|f| f.as_str());
    let site = match (entry.name.as_str(), form) {
        ("open_file", Some("detour")) if entry.bytes.len() == 15 => Site::Open,
        ("read_file", Some("detour")) if entry.bytes.len() == 16 => Site::Read,
        ("alloc", Some("callee")) => Site::Alloc,
        _ => return Err(BAD_ROW),
    };
    Ok(Row { rva, bytes: &entry.bytes, site })
}

fn shape(rows: &[Row<'_>]) -> Result<(), Refusal> {
    let sites: Vec<Site> = rows.iter().map(|row| row.site).collect();
    if sites == [Site::Open, Site::Read, Site::Alloc] { Ok(()) } else { Err(BAD_ROW) }
}

/// Installs the hooks on the image loaded at `image_base`, whose measured identity
/// is `observed`.
pub fn install(image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let table = SiteTable::parse(ROWS).map_err(|_| BAD_TABLE)?;
    install_table(&table, image_base, observed)
}

/// [`install`] over a given table: every check before the first write.
pub fn install_table(table: &SiteTable, image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let rows: Vec<Row<'_>> = install::rows(table, observed, &[SEAM], REFUSALS, decode)?;
    shape(&rows)?;
    // SAFETY: a caller-supplied loaded image; the span is the row's bytes.
    unsafe { install::live(image_base, rows.iter().map(|row| (row.rva, row.bytes)), REFUSALS) }?;
    let [open, read, alloc] = rows.as_slice() else { return Err(BAD_ROW) };
    ALLOC.store(image_base + alloc.rva, Ordering::Release);
    for (row, hook, original) in [(open, super::open_file as *const () as usize, &OPEN), (read, super::read_file as *const () as usize, &READ)] {
        // SAFETY: the bytes were just compared with the image and the title has not
        // started (the writer refuses otherwise); they are whole instructions
        // without a relative operand, and the hook has the function's signature.
        unsafe { detour(image_base + row.rva, row.bytes, &[], hook, original) }.map_err(|_| PATCH_FAILED)?;
    }
    Ok(())
}

/// Offline audit of the compiled-in rows against `image` (read-only).
pub fn audit(image: &[u8], observed: &ImageIdentity) -> crate::audit::Audit {
    let Ok(table) = SiteTable::parse(ROWS) else {
        return crate::audit::Audit::refused("taken-out-files", BAD_TABLE);
    };
    crate::audit::run(
        "taken-out-files",
        &table,
        image,
        observed,
        &[SEAM],
        REFUSALS,
        decode,
        |row| (row.rva, row.bytes.len(), row.site != Site::Alloc),
        shape,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rows_are_two_detours_and_the_allocator() {
        let table = SiteTable::parse(ROWS).unwrap();
        let mut rows: Vec<Row<'_>> = table.by_seam(SEAM).into_iter().map(decode).collect::<Result<_, _>>().unwrap();
        assert_eq!(rows.len(), table.sites.len());
        assert_eq!(shape(&rows), Ok(()));
        rows.swap(0, 1);
        assert_eq!(shape(&rows), Err(BAD_ROW));
    }

    #[test]
    fn a_row_of_another_form_and_another_image_are_refused_by_name() {
        let mut table = SiteTable::parse(ROWS).unwrap();
        let other = ImageIdentity { blake3: "0".repeat(64), ..table.image.clone() };
        assert_eq!(install_table(&table, 0, &other), Err(BAD_IMAGE));
        let form = enginehook_seam::sitetable::Field::Str("callee".into());
        table.sites[0].fields.insert("form".into(), form);
        assert!(matches!(decode(&table.sites[0]), Err(e) if e == BAD_ROW));
    }
}
