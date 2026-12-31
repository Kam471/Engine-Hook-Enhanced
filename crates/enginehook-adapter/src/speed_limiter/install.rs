//! Site rows and installation of the notch and the speed limiter: every row
//! is compared with the loaded image before the first write.

use std::sync::atomic::Ordering;

use enginehook_contract::refusal::Refusal;
use enginehook_seam::install::{self, Names};
use enginehook_seam::sitetable::{ImageIdentity, SiteEntry, SiteTable};
use enginehook_seam::{call_site, call_target};

use super::{SEAM, STATE_SINCE, TITLE, limiter};

const ROWS: &str = include_str!("../../sites/speed-limiter.toml");

const BAD_TABLE: Refusal = Refusal::new("speed-limiter-site-table");
const BAD_IMAGE: Refusal = Refusal::new("speed-limiter-image-mismatch");
const BAD_ROW: Refusal = Refusal::new("speed-limiter-site-row");
const BAD_BYTES: Refusal = Refusal::new("speed-limiter-site-bytes");
const PATCH_FAILED: Refusal = Refusal::new("speed-limiter-patch-failed");
const REFUSALS: Names = Names { image: BAD_IMAGE, row: BAD_ROW, bytes: BAD_BYTES };

/// The rows that name an address, in the order of [`super::Title`]: the
/// redirected calls first, then the functions the hooks call, the variable last.
const NAMES: [&str; TITLE.len()] = [
    "notch_profile",
    "notch_gate",
    "notch_source",
    "drive",
    "drive_update",
    "set_flag",
    "blocked",
    "main_view",
    "is_current",
    "vehicle_data",
    "driving_of",
    "gears_of",
    "pull_index",
    "control_record",
    "control_input",
    "input_value",
    "input_flags",
];
const CALLS: usize = 5;
/// The values the hooks rely on, by row.
const NUMBERS: [(&str, u32); 2] = [("wait", limiter::WAIT_MS), ("stamp", STATE_SINCE as u32)];

/// Our function for each redirected call, in the order of [`NAMES`].
fn hooks() -> [usize; CALLS] {
    [
        super::notch_profile as *const () as usize,
        super::notch_gate as *const () as usize,
        super::notch_source as *const () as usize,
        super::drive as *const () as usize,
        super::drive_update as *const () as usize,
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum What {
    /// A call that comes to us as it is, and where it goes (RVA).
    CallRedirect(usize),
    /// The entry of a function the hooks call.
    Callee,
    /// An instruction that names a variable (RVA).
    Global(usize),
    /// An instruction with a value the hooks rely on.
    Number(u32),
}

#[derive(Debug)]
pub struct Row<'a> {
    pub(super) name: &'a str,
    pub(super) rva: usize,
    pub(super) bytes: &'a [u8],
    pub(super) what: What,
}

pub(super) fn decode(entry: &SiteEntry) -> Result<Row<'_>, Refusal> {
    entry.verify().map_err(|_| BAD_ROW)?;
    let rva = entry.rva.and_then(|rva| usize::try_from(rva).ok()).ok_or(BAD_ROW)?;
    let number = |key: &str| {
        entry.fields.get(key).and_then(|f| f.as_int()).and_then(|v| usize::try_from(v).ok()).ok_or(BAD_ROW)
    };
    let bytes = &entry.bytes[..];
    let operand = || {
        let at = number("operand")?;
        let four = bytes.get(at..at.saturating_add(4)).ok_or(BAD_ROW)?;
        four.try_into().map(i32::from_le_bytes).map_err(|_| BAD_ROW)
    };
    let what = match entry.fields.get("form").and_then(|f| f.as_str()) {
        Some("call-redirect") => {
            let to = number("target_rva")?;
            if bytes.len() != 5 || call_target(rva, bytes) != Some(to) {
                return Err(BAD_ROW);
            }
            What::CallRedirect(to)
        }
        Some("callee") => What::Callee,
        Some("global") => {
            let (instruction, to) = (number("instruction")?, number("global_rva")?);
            let next = i64::try_from(rva + instruction).map_err(|_| BAD_ROW)?;
            if instruction != bytes.len() || usize::try_from(next + i64::from(operand()?)) != Ok(to) {
                return Err(BAD_ROW);
            }
            What::Global(to)
        }
        Some("number") => {
            let value = u32::try_from(number("value")?).map_err(|_| BAD_ROW)?;
            if operand()? as u32 != value {
                return Err(BAD_ROW);
            }
            What::Number(value)
        }
        _ => return Err(BAD_ROW),
    };
    Ok(Row { name: &entry.name, rva, bytes, what })
}

/// Every row once and of its form, and the values those the hooks use.
fn shape(rows: &[Row<'_>]) -> Result<(), Refusal> {
    let of = |name: &str| rows.iter().find(|row| row.name == name).map(|row| row.what);
    let addresses = NAMES.iter().enumerate().all(|(index, name)| match of(name) {
        Some(What::CallRedirect(_)) => index < CALLS,
        Some(What::Callee) => (CALLS..NAMES.len() - 1).contains(&index),
        Some(What::Global(_)) => index == NAMES.len() - 1,
        _ => false,
    });
    let numbers = NUMBERS.iter().all(|&(name, value)| of(name) == Some(What::Number(value)));
    if rows.len() == NAMES.len() + NUMBERS.len() && addresses && numbers { Ok(()) } else { Err(BAD_ROW) }
}

/// Installs the seam on the image loaded at `image_base`, whose measured
/// identity is `observed`. The option and the pad are asked as the game runs.
pub fn install(image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let table = SiteTable::parse(ROWS).map_err(|_| BAD_TABLE)?;
    install_table(&table, image_base, observed)
}

/// [`install`] over a given table: every check before the first write.
pub fn install_table(table: &SiteTable, image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let rows: Vec<Row<'_>> = install::rows(table, observed, &[SEAM], REFUSALS, decode)?;
    shape(&rows)?;
    // SAFETY: a caller-supplied loaded image; the window is the row's bytes.
    unsafe { install::live(image_base, rows.iter().map(|row| (row.rva, row.bytes)), REFUSALS) }?;
    let named = |name: &str| rows.iter().find(|row| row.name == name).ok_or(BAD_ROW);
    for (name, address) in NAMES.iter().zip(&TITLE) {
        let row = named(name)?;
        let to = match row.what {
            What::CallRedirect(to) | What::Global(to) => to,
            What::Callee => row.rva,
            What::Number(_) => return Err(BAD_ROW),
        };
        address.store(image_base + to, Ordering::Release);
    }
    for (name, hook) in NAMES.iter().zip(hooks()) {
        let row = named(name)?;
        let call: &[u8; 5] = row.bytes.try_into().map_err(|_| BAD_ROW)?;
        // SAFETY: a direct call whose bytes were just compared, and a
        // function of its signature; the title has not started.
        unsafe { call_site(image_base + row.rva, call, hook) }.map_err(|_| PATCH_FAILED)?;
    }
    Ok(())
}

/// Offline audit of the compiled-in rows against `image` (read-only).
pub fn audit(image: &[u8], observed: &ImageIdentity) -> crate::audit::Audit {
    let Ok(table) = SiteTable::parse(ROWS) else {
        return crate::audit::Audit::refused("speed-limiter", BAD_TABLE);
    };
    crate::audit::run(
        "speed-limiter",
        &table,
        image,
        observed,
        &[SEAM],
        REFUSALS,
        decode,
        |row| (row.rva, row.bytes.len(), matches!(row.what, What::CallRedirect(_))),
        shape,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(table: &SiteTable) -> Vec<Row<'_>> {
        table.by_seam(SEAM).into_iter().map(decode).collect::<Result<_, _>>().unwrap()
    }

    #[test]
    fn the_rows_decode_to_their_calls_functions_and_values() {
        let table = SiteTable::parse(ROWS).unwrap();
        let rows = rows(&table);
        assert_eq!(rows.len(), table.sites.len());
        shape(&rows).unwrap();
        let what = |name: &str| rows.iter().find(|row| row.name == name).unwrap().what;
        assert_eq!(what("notch_source"), What::CallRedirect(0xd1b010));
        assert_eq!(what("drive"), What::CallRedirect(0x381fd30));
        assert_eq!(what("drive_update"), What::CallRedirect(0x2e16180));
        assert_eq!(what("input_flags"), What::Global(0xa9b3f50));
        assert_eq!(what("wait"), What::Number(1750));
    }

    #[test]
    fn a_row_missing_of_the_wrong_form_or_with_another_value_is_refused_by_name() {
        let table = SiteTable::parse(ROWS).unwrap();
        for (name, what) in [
            ("drive", What::Callee),
            ("blocked", What::CallRedirect(0x4fa7490)),
            ("input_flags", What::Callee),
            ("wait", What::Number(1751)),
        ] {
            let mut rows = rows(&table);
            rows.iter_mut().find(|row| row.name == name).unwrap().what = what;
            assert_eq!(shape(&rows), Err(BAD_ROW), "{name}");
        }
        let mut rows = rows(&table);
        rows.pop();
        assert_eq!(shape(&rows), Err(BAD_ROW));
    }

    #[test]
    fn another_image_is_refused_before_any_write() {
        let table = SiteTable::parse(ROWS).unwrap();
        let other = ImageIdentity { blake3: "0".repeat(64), ..table.image.clone() };
        assert_eq!(install_table(&table, 0, &other), Err(BAD_IMAGE));
    }
}
