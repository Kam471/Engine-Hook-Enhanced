//! Where the pre-create list lives: `recipes.log` of the pipeline store
//! ([`enginehook_cache::pipeline_logs`]).
//!
//! Each record is the bytes of [`list::encode`], a root signature under its key
//! and a pipeline under its recipe ([`Id`]). The log's own thread writes them, cuts a
//! torn end and steps over damage. A record that holds and does not decode
//! is a newer program's: it is counted, not used, and stays.
//!
//! **What a release brings.** The list beside the program ([`super::shipped`]) is added
//! once, by the preparation, with the extra lists of [`merge_extras`].
//!
//! **Import.** Earlier versions kept the list in a file of its own
//! (`pso-list/precreate.list`). The first open takes it over, each pipeline
//! once and on this build's root signatures ([`super::limit_roots`],
//! [`super::flavour::once`]), then writes the mark [`IMPORTED`]. The old file is only
//! read. One stopped in the middle has no mark: the next open does it again and
//! writes nothing twice. Until then whoever reads the list reads the old file
//! with it ([`read`]).
//!
//! **Drawn on another PC.** A list says nothing of what a draw asked for, and a variant no
//! draw asked for is not made. Beside an extra list `<name>.pso-list` may lie
//! `<name>.drawn`: the ids of the variants drawn there, as they are in that file
//! ([`Record::id`]), one of 32 hexadecimal digits on each line. They are taken as
//! those of a shipped list are ([`shipped::take::drawn_elsewhere`]), once for each content.

use std::collections::HashSet;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use enginehook_cache::pipeline_logs::{Opened, Recipes, Writer};
use enginehook_contract::refusal::Refusal;
use enginehook_core::pipelines::Form;

use super::list::{self, Id, List, Place, Record};
use super::merge::{self, Merged};
use super::shipped::{self, ShippedList};
use super::{LIST_IDENTITY, flavour, limit_roots};
use crate::pipeline::prepare::folders;

/// The mark of a finished import.
pub(in crate::pipeline) const IMPORTED: &str = "imported";
/// The extension of what was drawn on the PC of an extra list, beside it.
const DRAWN_EXT: &str = "drawn";
/// A line of such a file is no id: none of it is taken.
const DRAWN_FORMAT: Refusal = Refusal::new("precreate-drawn-format");
/// An import waits this long for the disk.
const LONG: Duration = Duration::from_secs(60);

fn named(refusal: Refusal) -> io::Error {
    io::Error::other(refusal.name())
}

/// What `recipes` holds, as it was recorded.
pub(super) fn of(recipes: &Recipes) -> List {
    let mut list = List::default();
    for (key, at, bytes) in recipes.bodies() {
        let before = list.records.len();
        list.take(at, bytes);
        if list.records.len() > before {
            list.keys.push(key);
        }
    }
    list
}

/// `list` on the stage keys of the current host and in this build's form, each
/// pipeline once ([`list::host`]).
fn host(list: List) -> List {
    let list = list::host(list);
    if !list.unread.is_empty() {
        tracing::warn!(refusal = "precreate-record-unknown", records = list.unread.len(), "pipeline: pre-create list has records of a newer build: kept, not used");
    }
    list
}

/// Hands one record to the logs' thread.
pub(in crate::pipeline) fn keep(writer: &Writer, id: Id, bytes: Vec<u8>) {
    match id {
        Id::Root(key) => writer.root(key, bytes),
        Id::Pso(recipe) => writer.recipe(recipe, bytes),
    }
}

/// The list file at `path`, an earlier version's or the `recipes.log` of another
/// machine, on this build's root signatures and each pipeline once; `None` without
/// one or with one of another format. With it its variants that `drawn` names, by the
/// ids they have in the file.
fn file(path: &Path, drawn: &HashSet<u128>) -> io::Result<Option<(List, Vec<Record>)>> {
    let mut old = list::read(path, LIST_IDENTITY)?;
    if let Some(recipes) = if old.header_ok { None } else { Recipes::file(path)? } {
        old = of(&recipes);
        old.header_ok = true;
    }
    if !old.header_ok {
        if path.exists() {
            tracing::warn!(refusal = "precreate-list-format", file = %path.display(), "pipeline: a pre-create list of another format or identity is left where it is, not read");
        }
        return Ok(None);
    }
    if old.damaged > 0 {
        tracing::warn!(refusal = "precreate-list-damaged", file = %path.display(), bytes = old.damaged, "pipeline: a pre-create list had damaged records; the rest is read");
    }
    let named: Vec<bool> = old.records.iter().map(|record| record.form() != Form::Base && drawn.contains(&record.id().key())).collect();
    let records = limit_roots::moved(std::mem::take(&mut old.records));
    let drawn = records.iter().zip(named).filter(|(_, named)| *named).map(|(record, _)| record.clone()).collect();
    let stay = flavour::once(&records);
    old.records = records.into_iter().zip(stay).filter_map(|(record, stays)| stays.then_some(record)).collect();
    old.places = vec![Place::default(); old.records.len()];
    old.keys.clear();
    Ok(Some((old, drawn)))
}

/// What was drawn on the PC of the extra list at `path`: the ids, and the mark of
/// having taken them. `None` without the file, or with one that is not read.
fn drawn_beside(path: &Path) -> Option<(HashSet<u128>, String)> {
    let path = path.with_extension(DRAWN_EXT);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => {
            tracing::warn!(refusal = "precreate-list-unreadable", file = %path.display(), %error, "pipeline: what was drawn with an extra list is not read");
            return None;
        }
    };
    let id = |line: &str| (line.len() == 32).then(|| u128::from_str_radix(line, 16).ok()).flatten();
    let Some(ids) = text.lines().map(id).collect() else {
        tracing::warn!(refusal = DRAWN_FORMAT.name(), file = %path.display(), "pipeline: what was drawn with an extra list is not taken");
        return None;
    };
    Some((ids, format!("drawn {:032x}", xxhash_rust::xxh3::xxh3_128(text.as_bytes()))))
}

/// What the old file under `root` holds that `held` lacks.
fn missing(root: &Path, held: &List) -> io::Result<List> {
    let Some((mut old, _)) = file(&folders::lists(root).join(list::FILE), &HashSet::new())? else { return Ok(List::default()) };
    let ids: HashSet<Id> = held.records.iter().map(Record::id).collect();
    old.records.retain(|record| !ids.contains(&record.id()));
    old.places.truncate(old.records.len());
    old.unread.retain(|bytes| !held.unread.contains(bytes));
    Ok(old)
}

/// Hands the records of `list` to the logs' thread and answers how many.
pub(super) fn add(writer: &Writer, records: &[Record], unread: &[Vec<u8>]) -> usize {
    for record in records {
        keep(writer, record.id(), list::encode(record));
    }
    for bytes in unread {
        // No build here knows its recipe: its own bytes name it.
        writer.recipe(xxhash_rust::xxh3::xxh3_128(bytes), bytes.clone());
    }
    records.len() + unread.len()
}

/// The list as this process uses it, from the logs just `opened` in `folder`
/// for the cache `root`; the first time with what earlier versions left there
/// (see the module text). An import that fails is logged and done again at the
/// next open.
pub(in crate::pipeline) fn open(root: &Path, folder: &Path, writer: &Writer, opened: &mut Opened) -> List {
    if opened.recipes.marked(IMPORTED) {
        return host(of(&opened.recipes));
    }
    match import(root, folder, writer, opened) {
        Ok(list) => list,
        Err(error) => {
            tracing::warn!(%error, "pipeline: the pre-create list of an earlier version was not taken over whole; the next start does it again");
            host(of(&opened.recipes))
        }
    }
}

fn import(root: &Path, folder: &Path, writer: &Writer, opened: &mut Opened) -> io::Result<List> {
    let begun = Instant::now();
    let flush = || writer.flush_until(Instant::now() + LONG).map_err(named);
    let old = missing(root, &of(&opened.recipes))?;
    let records = add(writer, &old.records, &old.unread);
    drop(old);
    flush()?;
    // Read back, for the places in the file.
    opened.recipes = Recipes::read(folder)?;
    let list = host(of(&opened.recipes));
    writer.mark(IMPORTED);
    flush()?;
    tracing::info!(records, ms = begun.elapsed().as_millis() as u64, "pipeline: pre-create list of an earlier version taken over; its files are only read");
    Ok(list)
}

/// The list under the game data folder `root` for a process that only looks, on this
/// host's stage keys. Before the import with the old file's records.
pub(super) fn read(root: &Path) -> io::Result<List> {
    let recipes = Recipes::read(&folders::store(root))?;
    let mut list = of(&recipes);
    if !recipes.marked(IMPORTED) {
        let old = missing(root, &list)?;
        list.records.extend(old.records);
        list.places.extend(old.places);
    }
    Ok(list::host(list))
}

/// `enginehook prewarm`: adds what the list a release brings (`shipped`) and the
/// `*.pso-list` files in the old folder under `root` hold and the list lacks
/// ([`merge`]), before anyone opens the logs.
pub(super) fn merge_extras(root: &Path, shipped: Option<&ShippedList>) -> io::Result<Merged> {
    let extras = merge::extra_files(&folders::lists(root));
    let mut out = Merged { extras: extras.len(), ..Merged::default() };
    let shipped = shipped.and_then(shipped::take::looked_at);
    if extras.is_empty() && shipped.is_none() {
        return Ok(out);
    }
    let (writer, opened) = Writer::open(&folders::store(root), None).map_err(named)?;
    let mut held = of(&opened.recipes);
    if let Some(shipped) = shipped
        && let Some(added) = shipped.join(&writer, &opened, &mut held)
    {
        out.added += added;
        writer.flush_until(Instant::now() + LONG).map_err(named)?;
        // Behind what it stands for, which is on the disk.
        writer.mark(shipped.mark());
    }
    let mut marks = Vec::new();
    for path in &extras {
        let beside = drawn_beside(path).filter(|(_, mark)| !opened.recipes.marked(mark));
        let (names, mark) = beside.unzip();
        let names = names.unwrap_or_default();
        let (extra, drawn) = match file(path, &names) {
            Ok(Some(extra)) => extra,
            Ok(None) => {
                out.refused += 1;
                continue;
            }
            Err(error) => {
                tracing::warn!(refusal = "precreate-list-unreadable", file = %path.display(), %error, "pipeline: extra pre-create list not read; not merged");
                out.refused += 1;
                continue;
            }
        };
        let before = held.records.len();
        held.records = merge::union(std::mem::take(&mut held.records), extra.records).0;
        let unread: Vec<Vec<u8>> = extra.unread.into_iter().filter(|bytes| !held.unread.contains(bytes)).collect();
        out.added += add(&writer, &held.records[before..], &unread);
        held.unread.extend(unread);
        if let Some(mark) = mark {
            shipped::take::drawn_elsewhere(&writer, &held.records, &drawn);
            tracing::info!(file = %path.display(), named = names.len(), found = drawn.len(), "pipeline: the variants drawn on the PC of an extra list count as drawn");
            marks.push(mark);
        }
    }
    out.total = held.records.len();
    writer.flush_until(Instant::now() + LONG).map_err(named)?;
    // Behind what they stand for, which is on the disk.
    marks.into_iter().for_each(|mark| writer.mark(mark));
    Ok(out)
}

#[cfg(test)]
#[path = "stored_tests.rs"]
mod tests;
