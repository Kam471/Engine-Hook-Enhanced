//! Installation of the title-pools rows: every check before the first write.

use enginehook_contract::refusal::Refusal;
use enginehook_seam::install::{self, Names};
use enginehook_seam::{call_site, jump_stub};
use enginehook_seam::sitetable::{ImageIdentity, SiteTable};

use super::plan::{self, Form, Row};
use super::{BAD_BYTES, BAD_IMAGE, BAD_ROW, BAD_TABLE, PATCH_FAILED, Pool, SEAM, counts, marks, pool_full};

const ROWS: &str = include_str!("../../sites/title-pools.toml");
const REFUSALS: Names = Names { image: BAD_IMAGE, row: BAD_ROW, bytes: BAD_BYTES };

/// `mov ecx, index; mov rax, stop; call rax`: the takers have the stack
/// aligned for a call where they break, and nothing comes back.
pub(super) fn full_stub(pool: Pool, stop: usize) -> Vec<u8> {
    let mut code = vec![0xB9];
    code.extend((pool as u32).to_le_bytes());
    code.extend([0x48, 0xB8]);
    code.extend((stop as u64).to_le_bytes());
    code.extend([0xFF, 0xD0]);
    code
}

/// Installs the seam on the image loaded at `image_base`.
pub fn install(image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let table = SiteTable::parse(ROWS).map_err(|_| BAD_TABLE)?;
    install_table(&table, image_base, observed)
}

/// [`install`] over a given table.
pub fn install_table(table: &SiteTable, image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let rows: Vec<Row<'_>> = install::rows(table, observed, &[SEAM], REFUSALS, plan::decode)?;
    plan::shape(&rows)?;
    // SAFETY: a caller-supplied loaded image; the span is the row's bytes.
    unsafe { install::live(image_base, rows.iter().map(|row| (row.rva, row.bytes)), REFUSALS) }?;
    for row in &rows {
        let at = image_base + row.rva;
        match row.form {
            Form::Store { pointer, places_at, used_at } => marks::watch(row.pool, image_base + pointer, places_at, used_at),
            Form::Count { lookup, places } => {
                counts::set_facts(row.pool, image_base + lookup, places);
                let old: &[u8; 5] = row.bytes.try_into().map_err(|_| BAD_ROW)?;
                // SAFETY: bytes just compared with the image: the direct call
                // of the lookup, whose signature the hook has; the title has
                // not started (the patch writer refuses otherwise).
                unsafe { call_site(at, old, counts::hook(row.pool) as *const () as usize) }.map_err(|_| PATCH_FAILED)?;
            }
            Form::Full => {
                // SAFETY: bytes just compared with the image; the title has
                // not started (the patch writer refuses otherwise); nothing
                // branches past the window's first byte, and the stub does
                // not come back.
                unsafe { jump_stub(at, row.bytes, &full_stub(row.pool, pool_full as *const () as usize)) }
                    .map_err(|_| PATCH_FAILED)?;
            }
        }
    }
    Ok(())
}

/// Offline audit of the compiled-in rows against `image` (read-only).
pub fn audit(image: &[u8], observed: &ImageIdentity) -> crate::audit::Audit {
    let Ok(table) = SiteTable::parse(ROWS) else {
        return crate::audit::Audit::refused("title-pools", BAD_TABLE);
    };
    crate::audit::run(
        "title-pools",
        &table,
        image,
        observed,
        &[SEAM],
        REFUSALS,
        plan::decode,
        |row| (row.rva, row.bytes.len(), row.patches()),
        plan::shape,
    )
}
