//! Site rows and installation of the title's sharpening: every row is compared
//! with the loaded image and all must agree on one global. Nothing is written.

use enginehook_contract::refusal::Refusal;
use enginehook_seam::install::{self, Names};
use enginehook_seam::sitetable::{ImageIdentity, SiteEntry, SiteTable};

use super::{INSTALLED, Installed, SEAM};

const ROWS: &str = include_str!("../../sites/title-sharpening.toml");

const BAD_TABLE: Refusal = Refusal::new("title-sharpening-site-table");
const BAD_IMAGE: Refusal = Refusal::new("title-sharpening-image-mismatch");
const BAD_ROW: Refusal = Refusal::new("title-sharpening-site-row");
const BAD_BYTES: Refusal = Refusal::new("title-sharpening-site-bytes");
const TWICE: Refusal = Refusal::new("title-sharpening-installed-twice");
const REFUSALS: Names = Names { image: BAD_IMAGE, row: BAD_ROW, bytes: BAD_BYTES };

/// `mov rax, [rip+manager]`.
const MANAGER: &[u8] = &[0x48, 0x8B, 0x05];
/// `mov rcx, [rax+8]; mov rax, [rcx]; call [rax+48h]; vmovss xmm0, [rax+..]`.
const ASK: &[u8] = &[0x48, 0x8B, 0x48, 0x08, 0x48, 0x8B, 0x01, 0xFF, 0x50, 0x48, 0xC5, 0xFA, 0x10, 0x80];
/// `vmovss [rip+..], xmm0`.
const STORE: &[u8] = &[0xC5, 0xFA, 0x11, 0x05];
/// `vmovss xmm0, [rip+..]`.
const READ: &[u8] = &[0xC5, 0xFA, 0x10, 0x05];
/// `lea rax, [rcx+..]`.
const CURRENT: &[u8] = &[0x48, 0x8D, 0x81];

/// What a row names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// The global (an RVA) is stored from the settings' member at `member`.
    Take { member: usize, global: usize },
    /// The current settings are at this offset of their manager.
    Current(usize),
    /// The global (an RVA) is read.
    Read(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row<'a> {
    pub rva: usize,
    pub bytes: &'a [u8],
    pub what: What,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub global_rva: usize,
    /// The title's own strength, from the manager.
    pub member: usize,
}

/// The four bytes in front of `rest`.
fn word(bytes: &[u8]) -> Option<(i32, &[u8])> {
    let (word, rest) = bytes.split_first_chunk::<4>()?;
    Some((i32::from_le_bytes(*word), rest))
}

/// What the `rip`-relative operand `disp` names in an instruction that ends at `end`.
fn global(end: usize, disp: i32) -> Option<usize> {
    usize::try_from(i64::try_from(end).ok()? + i64::from(disp)).ok()
}

fn take(end: usize, bytes: &[u8]) -> Option<What> {
    let (_, rest) = word(bytes.strip_prefix(MANAGER)?)?;
    let (member, rest) = word(rest.strip_prefix(ASK)?)?;
    let (disp, rest) = word(rest.strip_prefix(STORE)?)?;
    let member = usize::try_from(member).ok()?;
    rest.is_empty().then_some(What::Take { member, global: global(end, disp)? })
}

pub fn decode(entry: &SiteEntry) -> Result<Row<'_>, Refusal> {
    entry.verify().map_err(|_| BAD_ROW)?;
    let rva = entry.rva.and_then(|rva| usize::try_from(rva).ok()).ok_or(BAD_ROW)?;
    let bytes = &entry.bytes[..];
    let end = rva + bytes.len();
    let what = match entry.fields.get("form").and_then(|f| f.as_str()) {
        Some("take") => take(end, bytes),
        Some("current") => bytes.strip_prefix(CURRENT).and_then(word).and_then(|(at, rest)| {
            let at = usize::try_from(at).ok()?;
            (rest == [0xC3]).then_some(What::Current(at))
        }),
        Some("read") => bytes.strip_prefix(READ).and_then(word).and_then(|(disp, rest)| rest.is_empty().then_some(What::Read(global(end, disp)?))),
        _ => None,
    };
    Ok(Row { rva, bytes, what: what.ok_or(BAD_ROW)? })
}

/// One store and one place of the settings, and both readers name the global stored.
pub fn plan(rows: &[Row<'_>]) -> Result<Plan, Refusal> {
    let (mut taken, mut current, mut reads) = (None, None, Vec::new());
    for row in rows {
        let doubled = match row.what {
            What::Take { member, global } => taken.replace((member, global)).is_some(),
            What::Current(at) => current.replace(at).is_some(),
            What::Read(global) => {
                reads.push(global);
                false
            }
        };
        if doubled {
            return Err(BAD_ROW);
        }
    }
    let ((member, global_rva), current) = (taken.ok_or(BAD_ROW)?, current.ok_or(BAD_ROW)?);
    let member = current.checked_add(member).ok_or(BAD_ROW)?;
    if reads != [global_rva; 2] || !global_rva.is_multiple_of(4) || !member.is_multiple_of(4) {
        return Err(BAD_ROW);
    }
    Ok(Plan { global_rva, member })
}

/// Installs the seam on the image loaded at `image_base`, whose measured
/// identity is `observed`.
pub fn install(image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let table = SiteTable::parse(ROWS).map_err(|_| BAD_TABLE)?;
    install_table(&table, image_base, observed)
}

/// [`install`] over a given table: the image is compared, never written.
pub fn install_table(table: &SiteTable, image_base: usize, observed: &ImageIdentity) -> Result<(), Refusal> {
    let rows: Vec<Row<'_>> = install::rows(table, observed, &[SEAM], REFUSALS, decode)?;
    let plan = plan(&rows)?;
    // SAFETY: a caller-supplied loaded image; the span is the row's bytes.
    unsafe { install::live(image_base, rows.iter().map(|row| (row.rva, row.bytes)), REFUSALS) }?;
    INSTALLED.set(Installed { global: image_base + plan.global_rva, member: plan.member }).map_err(|_| TWICE)
}

/// Offline audit of the compiled-in rows against `image` (read-only).
pub fn audit(image: &[u8], observed: &ImageIdentity) -> crate::audit::Audit {
    let Ok(table) = SiteTable::parse(ROWS) else {
        return crate::audit::Audit::refused("title-sharpening", BAD_TABLE);
    };
    crate::audit::run(
        "title-sharpening",
        &table,
        image,
        observed,
        &[SEAM],
        REFUSALS,
        decode,
        |row| (row.rva, row.bytes.len(), false),
        |rows| plan(rows).map(|_| ()),
    )
}
