//! Site rows and installation of the Exit Game row: both rows are compared
//! with the loaded image before the first write.

use std::sync::atomic::Ordering;

use enginehook_contract::refusal::Refusal;
use enginehook_seam::install::{self, Names};
use enginehook_seam::sitetable::{ImageIdentity, SiteEntry, SiteTable};
use enginehook_seam::{call_site, call_target, detour};

use super::{EVENT, SEAM, SHOW, menu_event, row_shown};

const ROWS: &str = include_str!("../../sites/exit-game.toml");

const BAD_TABLE: Refusal = Refusal::new("exit-game-site-table");
const BAD_IMAGE: Refusal = Refusal::new("exit-game-image-mismatch");
const BAD_ROW: Refusal = Refusal::new("exit-game-site-row");
const BAD_BYTES: Refusal = Refusal::new("exit-game-site-bytes");
const PATCH_FAILED: Refusal = Refusal::new("exit-game-patch-failed");
const REFUSALS: Names = Names { image: BAD_IMAGE, row: BAD_ROW, bytes: BAD_BYTES };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Form {
    /// The call that says whether the row is shown, and the function it names.
    Shown { target: usize },
    /// The entry of the function that sends the interface's events.
    Event,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Row<'a> {
    pub(super) form: Form,
    pub(super) rva: usize,
    pub(super) bytes: &'a [u8],
}

pub(super) fn decode(entry: &SiteEntry) -> Result<Row<'_>, Refusal> {
    entry.verify().map_err(|_| BAD_ROW)?;
    let rva = entry.rva.and_then(|rva| usize::try_from(rva).ok()).ok_or(BAD_ROW)?;
    let form = match (&entry.name[..], entry.fields.get("form").and_then(|f| f.as_str())) {
        ("row_shown", Some("call")) => {
            let stated = entry.fields.get("target_rva").and_then(|f| f.as_int()).and_then(|v| usize::try_from(v).ok());
            let target = call_target(rva, &entry.bytes).ok_or(BAD_ROW)?;
            if stated != Some(target) {
                return Err(BAD_ROW);
            }
            Form::Shown { target }
        }
        ("menu_event", Some("detour")) => Form::Event,
        _ => return Err(BAD_ROW),
    };
    Ok(Row { form, rva, bytes: &entry.bytes })
}

/// One of each, the event's first: the row is never shown without it.
pub(super) fn ordered<'a>(rows: &[Row<'a>]) -> Result<[Row<'a>; 2], Refusal> {
    match rows {
        [shown @ Row { form: Form::Shown { .. }, .. }, event @ Row { form: Form::Event, .. }] => Ok([*event, *shown]),
        _ => Err(BAD_ROW),
    }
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
    let rows = ordered(&rows)?;
    // SAFETY: a caller-supplied loaded image; the window is the row's bytes.
    unsafe { install::live(image_base, rows.iter().map(|row| (row.rva, row.bytes)), REFUSALS) }?;
    for row in &rows {
        let at = image_base + row.rva;
        match row.form {
            // SAFETY: the function's first bytes, just compared: whole instructions, none relative,
            // that no branch enters elsewhere; the hook has its signature; the title has not
            // started (the writer refuses otherwise).
            Form::Event => unsafe { detour(at, row.bytes, &[], menu_event as *const () as usize, &EVENT) }.map_err(|_| PATCH_FAILED)?,
            Form::Shown { target } => {
                let old: &[u8; 5] = row.bytes.try_into().map_err(|_| BAD_ROW)?;
                SHOW.store(image_base + target, Ordering::Release);
                // SAFETY: the call just compared; the hook has the signature of the function it
                // names; the title has not started (the writer refuses otherwise).
                unsafe { call_site(at, old, row_shown as *const () as usize) }.map_err(|_| PATCH_FAILED)?;
            }
        }
    }
    Ok(())
}

/// Offline audit of the compiled-in rows against `image` (read-only).
pub fn audit(image: &[u8], observed: &ImageIdentity) -> crate::audit::Audit {
    let Ok(table) = SiteTable::parse(ROWS) else {
        return crate::audit::Audit::refused("exit-game", BAD_TABLE);
    };
    crate::audit::run("exit-game", &table, image, observed, &[SEAM], REFUSALS, decode, |row| (row.rva, row.bytes.len(), true), |rows| ordered(rows).map(drop))
}
