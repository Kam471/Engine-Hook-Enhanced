//! Site rows and installation of the distances: every row is compared with the
//! loaded image and all must agree on one table. Nothing is written.

use enginehook_contract::refusal::Refusal;
use enginehook_seam::call_target;
use enginehook_seam::install::{self, Names};
use enginehook_seam::sitetable::{ImageIdentity, SiteEntry, SiteTable};

use super::{INSTALLED, Installed, SEAM};

const ROWS: &str = include_str!("../../sites/title-distances.toml");

const BAD_TABLE: Refusal = Refusal::new("title-distances-site-table");
const BAD_IMAGE: Refusal = Refusal::new("title-distances-image-mismatch");
const BAD_ROW: Refusal = Refusal::new("title-distances-site-row");
const BAD_BYTES: Refusal = Refusal::new("title-distances-site-bytes");
const TWICE: Refusal = Refusal::new("title-distances-installed-twice");
const REFUSALS: Names = Names { image: BAD_IMAGE, row: BAD_ROW, bytes: BAD_BYTES };

/// The entries the small console has a lower number for.
pub const LEVELS: usize = 12;
/// The grass (`lod_mult_grass`); the other entries are the ground's
/// (`lod_mult_terrain_*`) and the surroundings' (`lod_mult_environment_*`).
pub const GRASS: usize = 0x10;
/// Bytes of the title's table.
const TABLE: usize = 0x80;

/// One entry of the table and the title's number for the small console.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Level {
    pub entry: usize,
    pub small: f32,
}

/// What a row names, as an RVA.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// The function the world start calls.
    Call(usize),
    /// A piece of that function, and whether it ends with its `ret`.
    Fill { last: bool },
    /// The table, from the function's first store.
    Table(usize),
    /// Entry `.0`, read at `.1`.
    Read(usize, usize),
    Level(Level),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row<'a> {
    pub rva: usize,
    pub bytes: &'a [u8],
    pub what: What,
}

/// Where the table is and what the small console has in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub table_rva: usize,
    pub levels: [Level; LEVELS],
}

/// What the `rip`-relative operand that ends the instruction at `rva` names.
fn global(rva: usize, bytes: &[u8], opcode: &[u8]) -> Option<usize> {
    let disp = i32::from_le_bytes(bytes.strip_prefix(opcode)?.try_into().ok()?);
    usize::try_from(i64::try_from(rva + bytes.len()).ok()? + i64::from(disp)).ok()
}

pub fn decode(entry: &SiteEntry) -> Result<Row<'_>, Refusal> {
    entry.verify().map_err(|_| BAD_ROW)?;
    let rva = entry.rva.and_then(|rva| usize::try_from(rva).ok()).ok_or(BAD_ROW)?;
    let bytes = &entry.bytes[..];
    let slot = || {
        let at = entry.fields.get("entry")?.as_int()?;
        usize::try_from(at).ok().filter(|at| at.is_multiple_of(4) && *at < TABLE)
    };
    let what = match entry.fields.get("form").and_then(|f| f.as_str()) {
        Some("fill-call") => call_target(rva, bytes).map(What::Call),
        Some("fill") => Some(What::Fill { last: bytes.last() == Some(&0xC3) }),
        // mov [rip+disp], eax
        Some("table-store") => global(rva, bytes, &[0x89, 0x05]).map(What::Table),
        // vmovss, vmovsd, vmovups xmm and vmovups ymm, [rip+disp]
        Some("read") => slot().and_then(|slot| {
            let opcodes = [0xFA, 0xFB, 0xF8, 0xFC].map(|kind| [0xC5, kind, 0x10, 0x05]);
            opcodes.iter().find_map(|opcode| global(rva, bytes, opcode)).map(|at| What::Read(slot, at))
        }),
        Some("level") => slot().and_then(|entry| {
            let small = f32::from_le_bytes(bytes.first_chunk::<4>().copied()?);
            (small > 0.0 && small <= 1.0).then_some(What::Level(Level { entry, small }))
        }),
        _ => None,
    };
    Ok(Row { rva, bytes, what: what.ok_or(BAD_ROW)? })
}

/// The call names the function whose pieces follow one another from its first
/// byte to its `ret`; its first store and every read name one table; each
/// entry has one number, the grass among them.
pub fn plan(rows: &[Row<'_>]) -> Result<Plan, Refusal> {
    let (mut call, mut table) = (None, None);
    let (mut pieces, mut reads, mut levels) = (Vec::new(), Vec::new(), Vec::new());
    for row in rows {
        let doubled = match row.what {
            What::Call(target) => call.replace(target).is_some(),
            What::Table(at) => table.replace(at).is_some(),
            What::Fill { last } => {
                pieces.push((row.rva, row.rva + row.bytes.len(), last));
                false
            }
            What::Read(entry, at) => {
                reads.push((entry, at));
                false
            }
            What::Level(level) => {
                let doubled = levels.iter().any(|other: &Level| other.entry == level.entry);
                levels.push(level);
                doubled
            }
        };
        if doubled {
            return Err(BAD_ROW);
        }
    }
    let (call, table_rva) = (call.ok_or(BAD_ROW)?, table.ok_or(BAD_ROW)?);
    pieces.sort_unstable();
    let whole = pieces.first().is_some_and(|piece| piece.0 == call)
        && pieces.windows(2).all(|pair| pair[0].1 == pair[1].0 && !pair[0].2)
        && pieces.last().is_some_and(|piece| piece.2);
    let one_table = !reads.is_empty() && reads.iter().all(|(entry, at)| *at == table_rva + entry);
    if !whole || !one_table || !table_rva.is_multiple_of(4) || !levels.iter().any(|level| level.entry == GRASS) {
        return Err(BAD_ROW);
    }
    Ok(Plan { table_rva, levels: levels.try_into().map_err(|_| BAD_ROW)? })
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
    INSTALLED.set(Installed { table: image_base + plan.table_rva, levels: plan.levels }).map_err(|_| TWICE)
}

/// Offline audit of the compiled-in rows against `image` (read-only).
pub fn audit(image: &[u8], observed: &ImageIdentity) -> crate::audit::Audit {
    let Ok(table) = SiteTable::parse(ROWS) else {
        return crate::audit::Audit::refused("title-distances", BAD_TABLE);
    };
    crate::audit::run(
        "title-distances",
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
