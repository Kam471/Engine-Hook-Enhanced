//! The Mods page: the installed mods, what the next start of the game will do
//! with each, and a switch for it.
//!
//! The page decides nothing itself. The list is the game's own reading of the
//! folder ([`crate::mods::preview`]), and a switch is a line of the
//! `load_order.json` the game reads ([`enginehook_mods::set_enabled`]): no
//! file of a mod is written, moved or deleted. The folder is read on a thread
//! of its own, when the page shows and something may have changed.

mod code;
pub(super) mod page;
pub(super) mod words;

#[cfg(test)]
pub(super) mod tests;

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use anyhow::Result;
use enginehook_host::data_folder;
use enginehook_mods::{Scan, Status, held, texts};

use super::app::App;

/// The controls of the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Press {
    /// A mod, by its place in the list.
    Row(usize),
    /// Its switch, for the mouse.
    Switch(usize),
    OpenFolder,
    /// Ends the hold after a game that did not end in order.
    TurnOn,
    /// A control of the mods with their own code.
    Code(Code),
}

/// The controls of the mods with their own code. The two switches of the page
/// are drawn beside their rows, as those of the other mods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Code {
    /// All of them, on or off.
    All,
    AllSwitch,
    /// One file, by its place in the list.
    File(usize),
    FileSwitch(usize),
    /// The two answers to the question.
    No,
    Yes,
}

impl Press {
    /// The row a switch belongs to.
    pub fn row(self) -> Press {
        match self {
            Press::Switch(at) => Press::Row(at),
            Press::Code(Code::AllSwitch) => Press::Code(Code::All),
            Press::Code(Code::FileSwitch(at)) => Press::Code(Code::File(at)),
            other => other,
        }
    }

    pub fn is_row(self) -> bool {
        matches!(self, Press::Row(_) | Press::Code(Code::All | Code::File(_)))
    }
}

/// How a mod stands, for the colour of its state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Standing {
    Used,
    Off,
    LeftOut,
}

struct Row {
    id: String,
    name: String,
    details: String,
    state: String,
    standing: Standing,
    reasons: Vec<String>,
    /// The switch; `None`: there is nothing to switch.
    on: Option<bool>,
}

/// The folder as it was read.
struct Seen {
    data_dir: PathBuf,
    rows: Vec<Row>,
    /// About the folder as a whole.
    notes: Vec<String>,
    /// Every id the player's list can hold, by folder name.
    ids: Vec<String>,
    held: bool,
    running: bool,
    code: code::Seen,
}

/// What the page knows.
#[derive(Default)]
pub(super) struct Mods {
    seen: Option<Seen>,
    /// `seen`, or the reading in hand, is of the folder as it is now.
    fresh: bool,
    reading: bool,
    answer: Arc<Mutex<Option<Seen>>>,
    /// The question about code that waits for its answer.
    question: Option<code::Question>,
}

/// A text of a mod's author on one line.
fn plain(text: &str) -> String {
    text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().trim().to_owned()
}

/// The sentences that a row has room for.
const MOST_REASONS: usize = 4;

fn row_of(scan: &Scan, at: usize) -> Row {
    let m = &scan.mods[at];
    let mut reasons: Vec<String> = scan.reasons(at).iter().map(|said| plain(&said.sentence())).collect();
    if reasons.len() > MOST_REASONS {
        let more = reasons.len() - (MOST_REASONS - 1);
        reasons.truncate(MOST_REASONS - 1);
        reasons.push(words::more_reasons(more));
    }
    Row {
        id: m.manifest.id.clone(),
        name: plain(&m.shown()),
        details: words::details(&plain(&m.manifest.version), &plain(&m.manifest.author), &m.folder),
        state: scan.state_of(at).sentence(),
        standing: match m.status {
            Status::Active => Standing::Used,
            Status::Off | Status::Parked => Standing::Off,
            _ => Standing::LeftOut,
        },
        reasons,
        on: m.status.can_switch().then_some(m.wanted),
    }
}

/// Reads the folder; for a thread that may wait for the disk.
fn look(data_dir: &Path) -> Seen {
    let running = crate::play::is_running(data_dir);
    let scan = crate::mods::preview(data_dir, running);
    Seen {
        data_dir: data_dir.to_path_buf(),
        rows: (0..scan.mods.len()).map(|at| row_of(&scan, at)).collect(),
        // The hold has a place and words of its own on the page.
        notes: scan.notes.iter().filter(|said| said.text != texts::HELD_OFF).map(|said| plain(&said.sentence())).collect(),
        // The id of a manifest that cannot be read is not known.
        ids: scan.mods.iter().filter(|m| m.status != Status::Unreadable).map(|m| m.manifest.id.clone()).collect(),
        held: scan.held,
        running,
        code: code::look(data_dir),
    }
}

/// The mods folder of `data_dir`, made when it is not there yet.
pub(super) fn folder(data_dir: &Path) -> Result<PathBuf> {
    let dir = data_dir.join(enginehook_mods::DIR);
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

impl Mods {
    /// The folder may have changed: it is read again when the page shows.
    pub fn look_again(&mut self) {
        self.fresh = false;
    }

    pub fn reading(&self) -> bool {
        self.reading
    }

    /// Reads the folder of `data_dir` unless what is known is fresh; `news`
    /// is called on the reading thread once [`Mods::take`] has something.
    fn read(&mut self, data_dir: &Path, news: impl FnOnce() + Send + 'static) {
        if self.fresh || self.reading {
            return;
        }
        self.seen.take_if(|seen| seen.data_dir != data_dir);
        let (slot, data_dir) = (self.answer.clone(), data_dir.to_path_buf());
        let spawned = std::thread::Builder::new().name("launcher-mods".into()).spawn(move || {
            let seen = look(&data_dir);
            *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(seen);
            news();
        });
        (self.reading, self.fresh) = (spawned.is_ok(), spawned.is_ok());
    }

    /// Takes what was read. What changed meanwhile made it old: it is shown
    /// only when there is nothing else, and the next [`Mods::read`] reads again.
    pub fn take(&mut self) {
        self.reading = false;
        let answer = self.answer.lock().unwrap_or_else(PoisonError::into_inner).take();
        if answer.is_some() && (self.fresh || self.seen.is_none()) {
            self.seen = answer;
        }
    }

    /// The row after or before `row`, if there is one: the mods, then those
    /// with their own code.
    pub fn beside(&self, row: Press, forward: bool) -> Option<Press> {
        let seen = self.seen.as_ref()?;
        let files = (0..seen.code.files.len()).map(|at| Press::Code(Code::File(at)));
        let rows: Vec<Press> = (0..seen.rows.len()).map(Press::Row).chain([Press::Code(Code::All)]).chain(files).collect();
        let at = rows.iter().position(|r| *r == row)?;
        rows.get(if forward { at + 1 } else { at.checked_sub(1)? }).copied()
    }

    /// Turns mod `at` on or off in the player's list.
    fn switch(&mut self, at: usize) -> Result<()> {
        let Some(seen) = &mut self.seen else { return Ok(()) };
        let Some((row, on)) = seen.rows.get_mut(at).and_then(|row| row.on.map(|on| (row, !on))) else { return Ok(()) };
        enginehook_mods::set_enabled(&seen.data_dir.join(enginehook_mods::DIR), &seen.ids, &row.id, on)?;
        // The switch at once; what follows from it, for this mod and for those
        // that need it, comes with the next reading.
        (row.on, row.state, row.standing) = (Some(on), words::checking().to_owned(), Standing::Off);
        row.reasons.clear();
        self.fresh = false;
        Ok(())
    }

    fn turn_on(&mut self) -> Result<()> {
        let Some(seen) = &self.seen else { return Ok(()) };
        let dir = seen.data_dir.join(enginehook_mods::DIR);
        // The mark of a game that stopped becomes the hold, as at a start, and
        // the hold goes. The mark of a game that runs is not touched.
        if !crate::play::is_running(&seen.data_dir) {
            held::settle(&dir)?;
        }
        held::release(&dir)?;
        self.fresh = false;
        Ok(())
    }
}

impl App {
    /// Reads the mods folder in force, if that is needed.
    pub fn read_mods(&mut self, news: impl FnOnce() + Send + 'static) {
        if let Ok(config) = &self.config {
            self.mods.read(&config.data_dir, news);
        }
    }

    pub fn press_mods(&mut self, press: Press) {
        let Ok(config) = &self.config else { return };
        let done = data_folder::check_place(config).and_then(|()| match press {
            Press::Row(at) | Press::Switch(at) => self.mods.switch(at),
            Press::TurnOn => self.mods.turn_on(),
            Press::Code(press) => self.mods.press_code(press),
            // The window opens it.
            Press::OpenFolder => Ok(()),
        });
        match done {
            Ok(()) => self.notice = None,
            Err(e) => self.say(true, format!("Not saved: {e:#}")),
        }
    }
}
