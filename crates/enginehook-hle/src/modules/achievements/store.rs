//! The achievements file, `saves/enginehook-achievements.txt` in the data folder:
//! beside the titles' folders and in none of them, so that a new game or a
//! restored save takes no achievement away.
//!
//! ```text
//! enginehook-achievements 2 0123ABCD    the form, the title's id
//! 7 100 1798639680 game                 number, percent, when it was unlocked (Unix seconds, UTC), where
//! 9 100 1798639690 save                 unlocked before: found in a save at that time
//! 12 40 -
//! end 3
//! ```
//!
//! Form 1 has no last word: its unlocks are read as `game`. It is read, and
//! the next change writes form 2.
//!
//! It is written whole to a file beside it and renamed over the old one. A
//! damaged file is copied aside under another name before the good lines go on.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use enginehook_contract::durable;

pub const FILE: &str = enginehook_host::layout::ACHIEVEMENTS;
const HEAD: &str = "enginehook-achievements";
const FORM: &str = "2";
const OLD_FORM: &str = "1";
/// Where an unlock came from.
const GAME: &str = "game";
const SAVE: &str = "save";
/// The largest file read: a real one is a few KB.
const MOST_BYTES: u64 = 1 << 20;

/// How far one achievement is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    /// 0 to 100.
    pub percent: u8,
    /// When it was unlocked, Unix seconds; only at 100 percent.
    pub unlocked: Option<u64>,
    /// It was unlocked in an earlier game, and `unlocked` is when the title
    /// found it in the save.
    pub found: bool,
}

/// The numbers a title's achievements have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Numbers {
    /// They go from 1 to this.
    pub count: u32,
    /// The one for having all the others.
    pub last: u32,
}

impl Numbers {
    pub fn has(self, id: u32) -> bool {
        (1..=self.count).contains(&id) || id == self.last
    }
}

/// An achievement a report unlocked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unlock {
    pub id: u32,
    /// See [`Progress::found`].
    pub found: bool,
}

/// By number.
pub type Entries = BTreeMap<u32, Progress>;

/// Why the file is left alone.
#[derive(Debug)]
pub enum Fault {
    Disk(std::io::Error),
    /// Written by a later version of the program.
    Form(String),
    /// Of another title.
    Title(String),
}

impl Fault {
    pub fn name(&self) -> &'static str {
        match self {
            Fault::Disk(_) => "achievements-file-disk",
            Fault::Form(_) => "achievements-file-form",
            Fault::Title(_) => "achievements-file-title",
        }
    }
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fault::Disk(e) => write!(f, "{FILE}: {e}"),
            Fault::Form(form) => write!(f, "{FILE} has form {form:?}, this version knows {FORM}"),
            Fault::Title(title) => write!(f, "{FILE} is of the title {title}"),
        }
    }
}

/// What a file holds.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub entries: Entries,
    /// The first line that is wrong; the good ones are in `entries`.
    pub damaged: Option<usize>,
}

/// Reads the file of `title` (`None`: of any); one that is not there holds
/// nothing.
pub fn read(path: &Path, title: Option<u32>, numbers: Numbers) -> Result<Reading, Fault> {
    bytes(path).and_then(|bytes| bytes.map_or(Ok(Reading::default()), |bytes| parse(&bytes, title, numbers)))
}

fn bytes(path: &Path) -> Result<Option<Vec<u8>>, Fault> {
    match std::fs::metadata(path) {
        Ok(m) if m.len() > MOST_BYTES => return Err(Fault::Disk(std::io::Error::other("too large to be this file"))),
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(Fault::Disk(e)),
    }
    std::fs::read(path).map(Some).map_err(Fault::Disk)
}

fn parse(bytes: &[u8], title: Option<u32>, numbers: Numbers) -> Result<Reading, Fault> {
    let text = String::from_utf8_lossy(bytes);
    let mut lines = text.lines().enumerate();
    let head: Vec<&str> = lines.next().map(|(_, l)| l.split(' ').collect()).unwrap_or_default();
    let old = match head[..] {
        [HEAD, form @ (FORM | OLD_FORM), id] if u32::from_str_radix(id, 16).is_ok() => {
            if title.is_some_and(|title| id != format!("{title:08X}")) {
                return Err(Fault::Title(id.to_owned()));
            }
            form == OLD_FORM
        }
        [HEAD, form, ..] if ![FORM, OLD_FORM].contains(&form) && form.parse::<u32>().is_ok() => return Err(Fault::Form(form.to_owned())),
        _ => return Ok(Reading { entries: Entries::new(), damaged: Some(1) }),
    };
    let mut out = Reading::default();
    let mut ended = false;
    let mut last = 1;
    for (i, line) in lines {
        last = i + 1;
        if !ended && line.strip_prefix("end ").is_some_and(|n| n.parse() == Ok(out.entries.len())) {
            ended = true;
            continue;
        }
        match entry(line, old).filter(|(id, _)| numbers.has(*id)) {
            Some((id, progress)) if !ended && !out.entries.contains_key(&id) => drop(out.entries.insert(id, progress)),
            _ => out.damaged = out.damaged.or(Some(i + 1)),
        }
    }
    if !ended {
        out.damaged = out.damaged.or(Some(last));
    }
    Ok(out)
}

fn entry(line: &str, old: bool) -> Option<(u32, Progress)> {
    let parts: Vec<&str> = line.split(' ').collect();
    let (id, percent, unlocked, place) = match parts[..] {
        [id, percent, unlocked] => (id, percent, unlocked, None),
        [id, percent, unlocked, place] if !old => (id, percent, unlocked, Some(place)),
        _ => return None,
    };
    let found = match place {
        None | Some(GAME) => false,
        Some(SAVE) => true,
        Some(_) => return None,
    };
    let progress = match (percent.parse().ok()?, unlocked) {
        (100, when) if old || place.is_some() => Progress { percent: 100, unlocked: Some(when.parse().ok()?), found },
        (percent @ 1..100, "-") if place.is_none() => Progress { percent, unlocked: None, found },
        _ => return None,
    };
    Some((id.parse().ok()?, progress))
}

fn write(entries: &Entries, title: u32) -> String {
    use std::fmt::Write as _;
    let mut out = format!("{HEAD} {FORM} {title:08X}\n");
    for (id, p) in entries {
        let _ = match p.unlocked {
            Some(when) => writeln!(out, "{id} {} {when} {}", p.percent, if p.found { SAVE } else { GAME }),
            None => writeln!(out, "{id} {} -", p.percent),
        };
    }
    let _ = writeln!(out, "end {}", entries.len());
    out
}

/// The file while the title runs.
pub struct Store {
    path: PathBuf,
    title: u32,
    numbers: Numbers,
    entries: Entries,
}

impl Store {
    /// Opens the file. A damaged one is copied to
    /// `enginehook-achievements.damaged-<time>.txt` first; without that copy it
    /// is not touched and the store does not open.
    pub fn open(path: &Path, title: u32, numbers: Numbers, now: u64) -> Result<Store, Fault> {
        let old = bytes(path)?;
        let reading = old.as_deref().map_or(Ok(Reading::default()), |old| parse(old, Some(title), numbers))?;
        let store = Store { path: path.to_path_buf(), title, numbers, entries: reading.entries };
        if let (Some(line), Some(old)) = (reading.damaged, old) {
            let aside = path.with_file_name(format!("enginehook-achievements.damaged-{}.txt", enginehook_saves::copies::stamp(now)));
            durable::save(&aside, old).map_err(Fault::Disk)?;
            store.save(&store.entries).map_err(Fault::Disk)?;
            tracing::warn!(refusal = "achievements-file-damaged", line, kept = store.entries.len(), aside = %aside.file_name().unwrap_or_default().to_string_lossy(), "achievements: {FILE} is damaged: it is kept under another name, and its good lines go on");
        }
        tracing::info!(known = store.entries.len(), "achievements: kept in {FILE}");
        Ok(store)
    }

    /// Takes over what an earlier version of the program, used again after this
    /// file was begun, wrote to `loose`: of each number the higher percent, of
    /// two unlocks the first. `loose` then goes on beside this file as
    /// `enginehook-achievements.earlier-<time>.txt`. `false`: there is none.
    pub fn take_over(&mut self, loose: &Path, now: u64) -> Result<bool, Fault> {
        let Some(old) = bytes(loose)? else { return Ok(false) };
        let mut next = self.entries.clone();
        for (id, there) in parse(&old, Some(self.title), self.numbers)?.entries {
            let here = next.entry(id).or_insert(there);
            if there.percent > here.percent || there.percent == here.percent && there.unlocked < here.unlocked {
                *here = there;
            }
        }
        if next != self.entries {
            self.save(&next).map_err(Fault::Disk)?;
            self.entries = next;
        }
        let aside = self.path.with_file_name(format!("enginehook-achievements.earlier-{}.txt", enginehook_saves::copies::stamp(now)));
        durable::save(&aside, old).and_then(|()| std::fs::remove_file(loose)).map_err(Fault::Disk)?;
        Ok(true)
    }

    pub fn entries(&self) -> &Entries {
        &self.entries
    }

    pub fn title(&self) -> u32 {
        self.title
    }

    pub fn numbers(&self) -> Numbers {
        self.numbers
    }

    /// Takes the reported percents over and answers what it unlocked;
    /// `found` says of a number whether the title found it in a save. A percent
    /// only rises, and the first time of an unlock stays. Nothing changes
    /// unless the file is on the disk.
    pub fn report(&mut self, reported: &[(u32, u8)], found: impl Fn(u32) -> bool, now: u64) -> std::io::Result<Vec<Unlock>> {
        let mut next = self.entries.clone();
        let mut unlocked = Vec::new();
        for &(id, percent) in reported {
            if percent == 0 || next.get(&id).is_some_and(|p| p.percent >= percent) {
                continue;
            }
            let whole = percent >= 100;
            // The one for all the others follows from them: it was found where
            // every one of them was.
            let found = whole && if id == self.numbers.last { next.values().all(|p| p.unlocked.is_none() || p.found) } else { found(id) };
            if whole {
                unlocked.push(Unlock { id, found });
            }
            next.insert(id, Progress { percent: percent.min(100), unlocked: whole.then_some(now), found });
        }
        if next != self.entries {
            self.save(&next)?;
            self.entries = next;
        }
        Ok(unlocked)
    }

    fn save(&self, entries: &Entries) -> std::io::Result<()> {
        durable::save(&self.path, write(entries, self.title))
    }
}
