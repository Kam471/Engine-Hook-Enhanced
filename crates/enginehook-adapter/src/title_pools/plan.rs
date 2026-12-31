//! Decode of the title-pools rows into one plan. Pure: reads no code and
//! writes nothing.

use enginehook_contract::refusal::Refusal;
use enginehook_seam::call_target;
use enginehook_seam::sitetable::SiteEntry;

use super::{BAD_ROW, Pool};

/// `mov [rip+disp32], rdi`: a maker's store of its pool.
const STORE_RDI: [u8; 3] = [0x48, 0x89, 0x3D];
const INT3: u8 = 0xCC;
/// Past this no field of the 56-byte pool object begins.
const LAST_FIELD: usize = 52;

/// How many places a pool gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Places {
    /// The count the title's own configuration has.
    pub title: u32,
    /// The least the pool gets.
    pub least: u32,
    /// The most the title can index and hold.
    pub most: u32,
}

impl Places {
    /// The pool's places for the count the configuration gave; `None` past
    /// what the title can take.
    pub fn of(self, configured: u32) -> Option<u32> {
        Some(configured.max(self.least)).filter(|places| *places <= self.most)
    }
}

/// What one row does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// Patches nothing: where the title keeps the pool's address (RVA), and
    /// the offsets of the two counts in the pool.
    Store { pointer: usize, places_at: usize, used_at: usize },
    /// The taker's break with no place left.
    Full,
    /// The maker's call of the configuration's lookup (RVA).
    Count { lookup: usize, places: Places },
}

/// One decoded row.
#[derive(Debug, Clone, Copy)]
pub struct Row<'a> {
    pub pool: Pool,
    pub rva: usize,
    pub bytes: &'a [u8],
    pub form: Form,
}

impl Row<'_> {
    pub fn patches(&self) -> bool {
        !matches!(self.form, Form::Store { .. })
    }
}

fn field(entry: &SiteEntry, key: &str) -> Result<usize, Refusal> {
    entry.fields.get(key).and_then(|f| f.as_int()).and_then(|v| usize::try_from(v).ok()).ok_or(BAD_ROW)
}

fn count(entry: &SiteEntry, key: &str) -> Result<u32, Refusal> {
    field(entry, key).and_then(|v| u32::try_from(v).map_err(|_| BAD_ROW))
}

/// An offset of a 32-bit count in the pool object.
fn count_at(entry: &SiteEntry, key: &str) -> Result<usize, Refusal> {
    field(entry, key).and_then(|at| if at % 4 == 0 && at <= LAST_FIELD { Ok(at) } else { Err(BAD_ROW) })
}

/// One row: whole instructions, a pool and a form whose bytes match it.
pub fn decode(entry: &SiteEntry) -> Result<Row<'_>, Refusal> {
    entry.verify().map_err(|_| BAD_ROW)?;
    let rva = entry.rva.and_then(|rva| usize::try_from(rva).ok()).ok_or(BAD_ROW)?;
    let text = |key: &str| entry.fields.get(key).and_then(|f| f.as_str());
    let pool = text("pool").and_then(|key| Pool::ALL.into_iter().find(|pool| pool.key() == key)).ok_or(BAD_ROW)?;
    let bytes = entry.bytes.as_slice();
    let form = match (text("form"), bytes) {
        (Some("pool-store"), [a, b, c, disp @ ..]) if [*a, *b, *c] == STORE_RDI => {
            let disp = i32::from_le_bytes(disp.try_into().map_err(|_| BAD_ROW)?);
            let pointer = (rva + bytes.len()).checked_add_signed(disp as isize).ok_or(BAD_ROW)?;
            let (places_at, used_at) = (count_at(entry, "places_at")?, count_at(entry, "used_at")?);
            if places_at == used_at {
                return Err(BAD_ROW);
            }
            Form::Store { pointer, places_at, used_at }
        }
        (Some("pool-count"), _) => {
            let lookup = call_target(rva, bytes).filter(|to| field(entry, "lookup") == Ok(*to)).ok_or(BAD_ROW)?;
            let places = Places { title: count(entry, "title_places")?, least: count(entry, "places")?, most: count(entry, "most")? };
            if places.title == 0 || places.least <= places.title || places.most < places.least {
                return Err(BAD_ROW);
            }
            Form::Count { lookup, places }
        }
        (Some("pool-full"), [INT3, ..]) if bytes.len() >= 5 => Form::Full,
        _ => return Err(BAD_ROW),
    };
    Ok(Row { pool, rva, bytes, form })
}

/// The table's shape: each pool has its count, its store and its break, once,
/// and both counts come from one lookup.
pub fn shape(rows: &[Row<'_>]) -> Result<(), Refusal> {
    let once = |pool: Pool, form: fn(&Form) -> bool| rows.iter().filter(|row| row.pool == pool && form(&row.form)).count() == 1;
    let whole = Pool::ALL.into_iter().all(|pool| {
        once(pool, |form| matches!(form, Form::Store { .. }))
            && once(pool, |form| *form == Form::Full)
            && once(pool, |form| matches!(form, Form::Count { .. }))
    });
    let mut lookups = rows.iter().filter_map(|row| if let Form::Count { lookup, .. } = row.form { Some(lookup) } else { None });
    let first = lookups.next();
    if whole && lookups.all(|lookup| Some(lookup) == first) { Ok(()) } else { Err(BAD_ROW) }
}
