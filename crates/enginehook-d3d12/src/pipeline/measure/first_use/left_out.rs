//! The draws the title left out while its own create of their pipeline had not
//! ended (`pipeline-left-out.tsv`), and how long a wait would have been.
//!
//! Only an entry with a draw left out has a row; every other create costs one
//! look here at its end. Nothing reads the rows to decide anything.

use std::sync::LazyLock;

use super::*;

/// One entry of the title's pipeline cache whose draws were left out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct LeftOut {
    entry: usize,
    /// The first draw left out.
    at: u64,
    frame: u64,
    in_play: bool,
    last_frame: u64,
    draws: u32,
    /// When its create began, on whichever thread, and when it had ended and the
    /// entry had its pipeline.
    began: Option<u64>,
    ready: Option<u64>,
}

impl LeftOut {
    /// How long the draw would have waited: the rest of a create that ran, or
    /// the whole of one that had not begun, which it could run itself.
    fn wait(&self) -> Option<u64> {
        Some(self.ready?.saturating_sub(self.began?.max(self.at)))
    }
}

#[derive(Default)]
pub(super) struct Rows {
    of: HashMap<usize, LeftOut, Fast>,
    changed: bool,
}

impl Rows {
    pub(super) fn skip(&mut self, entry: usize, at: u64, frame: u64, in_play: bool) {
        let row = self.of.entry(entry).or_insert(LeftOut { entry, at, frame, in_play, ..LeftOut::default() });
        row.draws += 1;
        row.last_frame = row.last_frame.max(frame);
        self.changed = true;
    }

    /// The create of `entry` ended with a pipeline at `at`.
    pub(super) fn ended(&mut self, entry: usize, began: Option<u64>, at: u64) {
        if let Some(row) = self.of.get_mut(&entry) {
            row.began = row.began.or(began);
            row.ready.get_or_insert(at);
            self.changed = true;
        }
    }

    /// The rows in the order of their first draw.
    pub(super) fn sorted(&self) -> Vec<LeftOut> {
        let mut rows: Vec<LeftOut> = self.of.values().copied().collect();
        rows.sort_unstable_by_key(|row| (row.at, row.entry));
        rows
    }
}

static ROWS: LazyLock<Mutex<Rows>> = LazyLock::new(Mutex::default);

/// The title left a draw out: `entry` has no pipeline and the title's own
/// create of it had not ended. `made`: whether it has one by now, read again
/// here because the create may end before the row is there to be found.
#[cold]
pub fn left_out(entry: usize, made: impl FnOnce() -> bool) {
    if OUT.get().is_none() {
        return;
    }
    let (at, frame) = (now(), enginehook_telemetry::frame_times::frame_index());
    lock(&ROWS).skip(entry, at, frame, super::super::super::in_play());
    if made() {
        lock(&ROWS).ended(entry, None, now());
    }
}

/// The title's create of `entry`, begun at `began`, ended with a pipeline.
pub(super) fn ended(entry: usize, began: u64) {
    if OUT.get().is_some() {
        lock(&ROWS).ended(entry, Some(began), now());
    }
}

/// Whether a row changed since the last call.
pub(super) fn changed() -> bool {
    std::mem::take(&mut lock(&ROWS).changed)
}

pub(super) fn rows() -> Vec<LeftOut> {
    lock(&ROWS).sorted()
}

pub(super) fn table(book: &Book, rows: &[LeftOut]) -> String {
    let mut out = String::from(
        "at_ms\tframe\tin_play\tdraws\tlast_frame\tbegan_after_ms\tcreate_ms\tready_after_ms\twait_ms\tkind\tfront\tpixel\teffect\tplaced_before_ms\tprogram_before\tseen_before\tcolors\tdepth_format\tblend\tdepth\n",
    );
    // The first placement that names each program these rows ask about.
    let made = |row: &LeftOut| book.by_entry.get(&row.entry).copied();
    let mut placed: HashMap<usize, Option<(u64, u32)>, Fast> = rows.iter().filter_map(made).map(|(_, program)| (program, None)).collect();
    for placement in &book.placements {
        for program in &placement.programs {
            if let Some(first) = placed.get_mut(program) {
                first.get_or_insert((placement.at, placement.effect));
            }
        }
    }
    for row in rows {
        let of = made(row);
        let create = of.map(|(at, _)| book.creates[at as usize]);
        let named = of.and_then(|(_, program)| placed[&program]).filter(|(when, _)| *when <= row.at);
        let kind = match create.map(|create| create.shape) {
            None => "unknown",
            Some(Shape::Compute) => "compute",
            Some(Shape::Vertex) => "vertex",
            Some(Shape::Mesh) => "mesh",
        };
        let seen = match create.map_or(0, |create| create.name) {
            0 => "unknown",
            name if book.seen.contains(&name) => "1",
            _ => "0",
        };
        // Pipelines of its program the title had before the draw.
        let siblings = of.map_or(0, |(_, program)| {
            book.by_program.get(&program).map_or(0, |all| all.iter().filter(|&&at| book.creates[at as usize].at < row.at).count())
        });
        let create = create.unwrap_or_default();
        let _ = writeln!(
            out,
            "{:.3}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{kind}\t{:016x}\t{:016x}\t{}\t{}\t{siblings}\t{seen}\t{}\t{}\t{}\t{}",
            ms(row.at),
            row.frame,
            u8::from(row.in_play),
            row.draws,
            row.last_frame,
            // Below zero: it ran already.
            row.began.map_or(String::new(), |began| format!("{:.3}", ms(began) - ms(row.at))),
            cell(row.ready.zip(row.began).map(|(ready, began)| ready.saturating_sub(began))),
            cell(row.ready.map(|ready| ready.saturating_sub(row.at))),
            cell(row.wait()),
            create.front,
            create.pixel,
            named.map_or(String::new(), |(_, effect)| format!("{effect:08x}")),
            cell(named.map(|(when, _)| row.at - when)),
            list(&create.states.colors),
            create.states.depth_format,
            list(&create.states.blend),
            list(&create.states.depth),
        );
    }
    out
}

#[cfg(test)]
mod tests;
