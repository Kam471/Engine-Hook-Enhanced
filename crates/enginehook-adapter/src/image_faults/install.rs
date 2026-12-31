//! Site rows and installation of the counts: every row is compared with the
//! loaded image before the first write.

use enginehook_contract::refusal::Refusal;
use enginehook_seam::install::{self, Names};
use enginehook_seam::sitetable::{ImageIdentity, SiteEntry, SiteTable};
use enginehook_seam::{call_site, call_target};

use super::{AT, At, SEAM, box_covered, lamp_asks, lamps_done, room_done};

const ROWS: &str = include_str!("../../sites/image-faults.toml");

const BAD_TABLE: Refusal = Refusal::new("image-faults-site-table");
const BAD_IMAGE: Refusal = Refusal::new("image-faults-image-mismatch");
const BAD_ROW: Refusal = Refusal::new("image-faults-site-row");
const BAD_BYTES: Refusal = Refusal::new("image-faults-site-bytes");
const PATCH_FAILED: Refusal = Refusal::new("image-faults-patch-failed");
const REFUSALS: Names = Names { image: BAD_IMAGE, row: BAD_ROW, bytes: BAD_BYTES };

/// The questions whether a box is covered, each a call of its own.
const QUESTIONS: [&str; 6] = ["box_covered_0", "box_covered_1", "box_covered_2", "box_covered_3", "box_covered_4", "box_covered_5"];
const CALLS: [&str; 3] = ["lamps_done", "lamp_asks", "room_done"];
const FACTS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Row<'a> {
    pub name: &'a str,
    /// A call that goes to our hook; else an instruction that names a value.
    pub call: bool,
    pub rva: usize,
    pub bytes: &'a [u8],
    pub target: usize,
}

pub fn decode(entry: &SiteEntry) -> Result<Row<'_>, Refusal> {
    entry.verify().map_err(|_| BAD_ROW)?;
    let rva = entry.rva.and_then(|rva| usize::try_from(rva).ok()).ok_or(BAD_ROW)?;
    let bytes = &entry.bytes[..];
    let number = |key: &str| entry.fields.get(key).and_then(|f| f.as_int()).and_then(|v| usize::try_from(v).ok()).ok_or(BAD_ROW);
    let (operand, tail, target) = (number("operand")?, number("tail")?, number("target_rva")?);
    let named = || {
        let disp = i32::from_le_bytes(bytes.get(operand..operand.checked_add(4)?)?.try_into().ok()?);
        (operand + 4 + tail == bytes.len()).then(|| (rva + bytes.len()).checked_add_signed(disp as isize))?
    };
    let call = match entry.fields.get("form").and_then(|f| f.as_str()) {
        Some("call") if call_target(rva, bytes) == Some(target) => true,
        Some("fact") => false,
        _ => return Err(BAD_ROW),
    };
    if named() != Some(target) {
        return Err(BAD_ROW);
    }
    Ok(Row { name: &entry.name, call, rva, bytes, target })
}

/// The addresses of the rows in the image at `base`.
fn addresses(rows: &[Row<'_>], base: usize) -> Result<At, Refusal> {
    let of = |name: &str, call: bool| {
        let mut all = rows.iter().filter(|row| row.name == name);
        match (all.next(), all.next()) {
            (Some(row), None) if row.call == call => Ok(base + row.target),
            _ => Err(BAD_ROW),
        }
    };
    let covered = QUESTIONS.map(|name| of(name, true));
    let box_covered = covered[0]?;
    if rows.len() != CALLS.len() + QUESTIONS.len() + FACTS || covered.iter().any(|at| *at != Ok(box_covered)) {
        return Err(BAD_ROW);
    }
    let [lamps_done, lamp_asks, room_done] = CALLS.map(|name| of(name, true));
    let fact = |name: &str| of(name, false);
    Ok(At {
        lamps_done: lamps_done?,
        lamp_asks: lamp_asks?,
        room_done: room_done?,
        box_covered,
        records: fact("lamp_records")?,
        count: fact("lamp_count")?,
        limit: fact("lamp_limit")?,
        matrix: fact("camera_matrix")?,
        place: fact("camera_place")?,
        outside: fact("outside_seen")?,
    })
}

/// The rows' shape: each call and each fact once, one target for the questions.
pub fn shape(rows: &[Row<'_>]) -> Result<(), Refusal> {
    addresses(rows, 0).map(|_| ())
}

fn hook(name: &str) -> Option<usize> {
    let questions = [
        box_covered::<0> as *const () as usize,
        box_covered::<1> as *const () as usize,
        box_covered::<2> as *const () as usize,
        box_covered::<3> as *const () as usize,
        box_covered::<4> as *const () as usize,
        box_covered::<5> as *const () as usize,
    ];
    match name {
        "lamps_done" => Some(lamps_done as *const () as usize),
        "lamp_asks" => Some(lamp_asks as *const () as usize),
        "room_done" => Some(room_done as *const () as usize),
        _ => QUESTIONS.iter().position(|question| *question == name).map(|n| questions[n]),
    }
}

/// Installs the seam on the image loaded at `image_base`, whose measured
/// identity is `observed`.
pub fn install(image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let table = SiteTable::parse(ROWS).map_err(|_| BAD_TABLE)?;
    install_table(&table, image_base, observed)
}

/// [`install`] over a given table: every check before the first write.
pub fn install_table(table: &SiteTable, image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let rows: Vec<Row<'_>> = install::rows(table, observed, &[SEAM], REFUSALS, decode)?;
    let at = addresses(&rows, image_base)?;
    // SAFETY: a caller-supplied loaded image; the span is the row's bytes.
    unsafe { install::live(image_base, rows.iter().map(|row| (row.rva, row.bytes)), REFUSALS) }?;
    // The addresses first: a hook never finds them unset.
    AT.set(at).map_err(|_| PATCH_FAILED)?;
    for row in rows.iter().filter(|row| row.call) {
        let old: &[u8; 5] = row.bytes.try_into().map_err(|_| BAD_ROW)?;
        let hook = hook(row.name).ok_or(BAD_ROW)?;
        // SAFETY: bytes just compared with the image; the title has not
        // started (the patch writer refuses otherwise).
        if unsafe { call_site(image_base + row.rva, old, hook) }.is_err() {
            return Err(PATCH_FAILED);
        }
    }
    Ok(())
}

/// Offline audit of the compiled-in rows against `image` (read-only).
pub fn audit(image: &[u8], observed: &ImageIdentity) -> crate::audit::Audit {
    let Ok(table) = SiteTable::parse(ROWS) else {
        return crate::audit::Audit::refused("image-faults", BAD_TABLE);
    };
    crate::audit::run(
        "image-faults",
        &table,
        image,
        observed,
        &[SEAM],
        REFUSALS,
        decode,
        |row| (row.rva, row.bytes.len(), row.call),
        shape,
    )
}
