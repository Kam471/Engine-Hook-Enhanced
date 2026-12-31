//! The settings file: `key = value` lines, `#` comments, `##` the program's own.
//!
//! The file lives in the host's data folder ([`FILE_NAME`]). A value that is
//! not one of the key's choices, a key given twice and a line without a key are
//! told by line ([`Read::wrong`]) and cost nothing but themselves. A key this
//! build does not know is another build's ([`Unknown`]). Every save carries
//! these lines and the player's comments along; one whose setting gets another value makes room for it,
//! and a copy of the file stays. Only a file that cannot be read at all (the disk,
//! no UTF-8 text) is refused whole: the defaults hold until the user saves, and
//! that save keeps it beside the new one. A missing file is the defaults, until the first start writes one
//! ([`crate::hub::first_start`]). A key missing from a file always means
//! [`Settings::default`], never the first start's choice: an older file keeps
//! its meaning. Only `low_video_memory` is left to the next start there too:
//! nobody has asked its card.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::io::ErrorKind;
use std::path::Path;

use crate::knobs::{self, KNOBS};
use crate::model::{Field, Settings};
use crate::profiles::Profile;
use crate::speed::SpeedKnob;

mod items;
pub use items::THREADS;
use items::Item;

/// The file's name in the data folder.
pub const FILE_NAME: &str = "enginehook-settings.ini";

/// The value of a row of the picture that waits for the game's next start
/// ([`crate::first_start::Undecided`]). The launcher writes it: it has not
/// asked the card.
const FIRST_START: &str = "first_start";

/// The value of a number left to the port.
const AUTO: &str = "auto";

/// The value of a title level left to the title.
const TITLE_OWN: &str = "title";

/// The value of `console_profile` with none chosen.
const NONE: &str = "none";

/// Why a line of the file is not used; [`FileError::Io`] is about the whole file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileError {
    /// A line without `=`.
    Syntax { line: usize },
    /// A value that is not one of the key's choices, and what they are.
    BadValue { line: usize, key: String, value: String, allowed: String },
    /// The same key twice.
    Repeated { line: usize, key: String },
    /// The host refused the read or the write.
    Io(String),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileError::Syntax { line } => write!(f, "line {line}: expected key = value"),
            FileError::BadValue { line, key, value, .. } => write!(f, "line {line}: {key} cannot be {value}"),
            FileError::Repeated { line, key } => write!(f, "line {line}: {key} given twice"),
            FileError::Io(why) => write!(f, "{why}"),
        }
    }
}

impl FileError {
    /// What holds in place of the line, and what it could say: for the log.
    pub fn told(&self) -> String {
        match self {
            FileError::Syntax { .. } => format!("{self}; the line is not used"),
            FileError::BadValue { allowed, .. } => format!("{self}; its default is used. It can be: {allowed}"),
            FileError::Repeated { .. } => format!("{self}; the first line that can be read counts"),
            FileError::Io(_) => format!("{self}; the file is not used"),
        }
    }
}

/// The first key: which defaults the file was written with. A file without it is
/// older and wrote its defaults out like choices: its `on` of an effect that is
/// off by default now, and its `off` of a fix that is on now, say nothing.
const DEFAULTS_KEY: &str = "defaults";
const DEFAULTS: &str = "2";

/// EngineHook's own rows for people and traffic are in steps of ten: ours is the
/// step nearest to theirs. Theirs for people has another name.
fn density_of<'a>(key: &'a str, value: &'a str) -> (&'a str, &'a str) {
    let key = if key == "people_density" { "crowd_density" } else { key };
    let value = match (key, value) {
        ("crowd_density" | "traffic_density", "90") => "85",
        ("crowd_density" | "traffic_density", "80" | "70") => "75",
        ("crowd_density" | "traffic_density", "60") => "65",
        _ => value,
    };
    (key, value)
}

/// Keys of earlier builds, whose values are ignored: the sharpness of the
/// removed FSR 1; the pipelines, which are always prepared before play; the
/// frame log's key, which is in the keys file now ([`frame_log_key`]); the first
/// trigger rumble, written as Low without being asked for; Ray Reconstruction's
/// model in a row of its own.
const REMOVED: [&str; 5] = ["sharpness", "pipelines", "frame_log_key", "trigger_rumble", "rr_preset"];

/// What stands above such lines in a file this build wrote.
const OTHERS: &str = "## Lines this version does not know, cannot read or does nothing with, kept as they were";

/// A line whose key this build does not know.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unknown {
    pub line: usize,
    pub key: String,
}

/// `raw` without its `#` comment; a `#` inside double quotes is kept (a
/// quoted path).
fn strip_comment(raw: &str) -> &str {
    let mut quoted = false;
    for (at, c) in raw.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '#' if !quoted => return &raw[..at],
            _ => {}
        }
    }
    raw
}

/// What a file says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Read {
    pub settings: Settings,
    /// Its lines that are not used, but for those of [`Read::unknown`].
    pub wrong: Vec<FileError>,
    pub unknown: Vec<Unknown>,
    /// The line of each key of this build that has one, as the file has it: the
    /// one that counts, or a wrong one.
    lines: HashMap<String, String>,
    /// The keys whose line cannot be read.
    unread: HashSet<String>,
    /// The `#key = value` line of each key that is not set.
    unset: HashMap<String, String>,
    /// The player's own comments, by the key whose line they stand above;
    /// under no key those at the end.
    notes: HashMap<String, Vec<Note>>,
    /// The other lines nobody uses, as the file has them: of keys this build
    /// does not know, second ones of a key, and those without a key.
    apart: Vec<String>,
    /// The keys whose line says nothing: one of an older file ([`DEFAULTS_KEY`]).
    mute: HashSet<String>,
    /// An earlier build wrote it, whose words had no mark of their own.
    older: bool,
}

/// A comment of the player's, or a `#key = value` line until it is known whether the
/// key has another.
#[derive(Clone, Debug, PartialEq)]
struct Note {
    /// The line of the program's right above it; `None`: it stands before these;
    /// empty: there are none, and it stands right above the setting.
    after: Option<String>,
    text: String,
    unset: bool,
}

/// The key of a line that is not set: its name right behind the `#`.
fn unset_key(raw: &str) -> Option<&str> {
    let key = raw.strip_prefix('#')?.split_once('=')?.0;
    let key = key.strip_suffix(' ').unwrap_or(key);
    items::by_key(key).map(|_| key)
}

/// The key of a member of the title that this version does nothing with, with a
/// row or without one any more ([`knobs::GONE`]).
fn is_idle(key: &str) -> bool {
    items::by_key(key).is_none() && key.strip_prefix("title.").is_some_and(|key| knobs::by_key(key).is_some() || knobs::is_gone(key))
}

impl Read {
    /// Keeps the `notes` that stand above the line of `key`; `after`: the last of
    /// the program's words there.
    fn put_above(&mut self, key: &str, notes: &mut Vec<Note>, after: Option<&str>) {
        if after.is_none() {
            notes.iter_mut().for_each(|note| note.after = Some(String::new()));
        }
        self.notes.entry(key.to_owned()).or_default().append(notes);
    }

    /// Keeps a line nobody uses, with the notes right above it.
    fn set_apart(&mut self, notes: &mut Vec<Note>, raw: &str) {
        self.apart.extend(notes.drain(..).map(|note| note.text));
        self.apart.push(raw.to_owned());
    }

    /// The first line that is not used and how many more there are, for one
    /// line of the menus.
    pub fn first_unused(&self) -> Option<String> {
        let unknown = self.unknown.iter().map(|u| format!("line {}: unknown key {}", u.line, u.key));
        let mut all = self.wrong.iter().map(FileError::to_string).chain(unknown);
        let first = all.next()?;
        Some(match all.count() {
            0 => first,
            more => format!("{first} (+{more})"),
        })
    }
}

/// The settings of a text without a wrong line; the first of these otherwise.
#[cfg(test)]
pub fn parse(text: &str) -> Result<Settings, FileError> {
    let read = parse_all(text);
    read.wrong.into_iter().next().map_or(Ok(read.settings), Err)
}

/// Reads a whole file. A line that cannot be used costs nothing but itself: its
/// setting has its default, and of two lines of a key the first that can be
/// read counts. A leading UTF-8 byte order mark (an editor that saves one)
/// is skipped.
pub fn parse_all(text: &str) -> Read {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut read = Read::default();
    read.older = !text.lines().any(|line| line.starts_with("##")) && text.lines().any(|line| line.starts_with("# EngineHook settings"));
    let mut marked = false;
    let mut used: HashSet<&str> = HashSet::new();
    // The notes since the last setting, and the program's line above the next.
    let mut notes: Vec<Note> = Vec::new();
    let mut after: Option<&str> = None;
    for (index, raw) in text.lines().enumerate() {
        let (line, raw) = (index + 1, raw.trim());
        if raw.is_empty() {
            continue;
        }
        if raw.starts_with("##") {
            after = Some(raw);
            continue;
        }
        if raw.starts_with('#') {
            // The program's own line of such a member; the player's words above it stay.
            if raw[1..].split_once('=').is_some_and(|(key, _)| is_idle(key.trim_end())) {
                if !notes.is_empty() {
                    read.set_apart(&mut notes, raw);
                }
                continue;
            }
            let key = unset_key(raw);
            if key.is_some() || !read.older {
                notes.push(Note { after: after.map(str::to_owned), text: raw.to_owned(), unset: key.is_some() });
            }
            if let Some(key) = key {
                read.put_above(key, &mut notes, after.take());
            }
            continue;
        }
        let body = strip_comment(raw).trim();
        let Some((key, value)) = body.split_once('=').map(|(key, value)| (key.trim(), value.trim())) else {
            read.wrong.push(FileError::Syntax { line });
            read.set_apart(&mut notes, raw);
            continue;
        };
        if key == DEFAULTS_KEY {
            marked = true;
            read.put_above(key, &mut notes, after.take());
            continue;
        }
        // Its name in the first builds that had it.
        let key = if key == "beer_raw_reflections" { "max_ray_tracing" } else { key };
        let (key, value) = density_of(key, value);
        let Some(item) = items::by_key(key) else {
            if REMOVED.contains(&key) {
                continue;
            }
            // A member that cannot be set (an earlier build offered it) is no fault of the file.
            if !is_idle(key) {
                read.unknown.push(Unknown { line, key: key.to_owned() });
            }
            read.set_apart(&mut notes, raw);
            continue;
        };
        let mut with = read.settings.clone();
        let says_nothing = match item {
            Item::Row(Field::Effect(effect)) => value == "on" && !effect.default_on() && !marked,
            Item::Fix(fix) => value == "off" && fix.was_off() && !marked,
            _ => false,
        };
        if !says_nothing && item.set(&mut with, value).is_none() {
            read.wrong.push(FileError::BadValue { line, key: key.to_owned(), value: value.to_owned(), allowed: item.allowed() });
            if read.lines.contains_key(key) {
                read.set_apart(&mut notes, raw);
                continue;
            }
            read.unread.insert(key.to_owned());
        } else if used.insert(key) {
            read.settings = with;
            read.unread.remove(key);
            if says_nothing {
                read.mute.insert(key.to_owned());
            }
        } else {
            read.wrong.push(FileError::Repeated { line, key: key.to_owned() });
            read.set_apart(&mut notes, raw);
            continue;
        }
        read.apart.extend(read.lines.insert(key.to_owned(), raw.to_owned()));
        read.put_above(key, &mut notes, after.take());
    }
    read.notes.insert(String::new(), notes);
    for (key, notes) in &mut read.notes {
        if !read.lines.contains_key(key)
            && let Some(at) = notes.iter().rposition(|note| note.unset)
        {
            read.unset.insert(key.clone(), notes.remove(at).text);
        }
    }
    // An older file has one size for the counter and the menu.
    if !read.lines.contains_key("counter_size") {
        read.settings.counter_size = crate::hud::Size::of_scale(read.settings.overlay_scale);
    }
    // What follows is for files of earlier versions, which are read anew once. A
    // file that names the row for steady shadows, with a value or as an unset line,
    // is not one: the same values are the player's own choice there.
    let older = !read.lines.contains_key(SpeedKnob::SteadySun.key()) && !read.unset.contains_key(SpeedKnob::SteadySun.key());
    let mut anew: Vec<usize> = read.settings.retire_profile();
    // The PS5 Pro's profile had the sun's shadows ray traced until update 3.1:
    // trees threw squares. A file that has both rows as it set them gets the new ones.
    if older
        && let (Some(Profile::Ps5Pro), Some(sun), Some(cascades)) = (read.settings.console_profile, knobs::by_key("rt_sun"), knobs::by_key(knobs::SUN_CASCADES))
        && (read.settings.title[sun], read.settings.title[cascades]) == (Some(2), Some(0))
    {
        (read.settings.title[sun], read.settings.title[cascades]) = (None, Some(2));
        anew.extend([sun, cascades]);
    }
    // And the lamps' shadows the same way until 30 December (suspected of grey hair indoors).
    if older
        && let (Some(Profile::Ps5Pro), Some(lamps), Some(maps)) = (read.settings.console_profile, knobs::by_key("rt_local"), knobs::by_key("local_light_maps"))
        && (read.settings.title[lamps], read.settings.title[maps]) == (Some(2), Some(0))
    {
        (read.settings.title[lamps], read.settings.title[maps]) = (None, Some(2));
        anew.extend([lamps, maps]);
    }
    // A profile set soft shadows as a choice until 31 December; a file without the row
    // for steady shadows is from before. One the player chose beside a profile stays.
    if older
        && let (Some(profile), Some(soft)) = (read.settings.console_profile, knobs::by_key(knobs::SOFT_SHADOWS))
        && read.settings.title[soft].is_some()
        && profile.choices().contains(&(soft, read.settings.title[soft]))
        && KNOBS[soft].kind.bits(read.settings.title[soft].unwrap_or(0)) == crate::profiles::shipped(soft)
    {
        read.settings.title[soft] = None;
        anew.push(soft);
    }
    // Written with their new values, so that the next start does not find the old ones.
    let settings = &read.settings;
    for (key, item) in items::all() {
        let changed = key.strip_prefix("title.").and_then(knobs::by_key).is_some_and(|index| anew.contains(&index)) || !anew.is_empty() && *key == "console_profile";
        if changed && read.lines.contains_key(key) {
            read.lines.insert(key.clone(), format!("{key} = {}", item.value(settings)));
        }
    }
    // An older file can hold 5120x2880 without an upscaler.
    read.settings.keep_drawable();
    read
}

/// What stands above the settings. The line of the defaults is the first that
/// is no comment.
const HEAD: &str = "\
## EngineHook settings

## The game reads this file when it starts. Close the game before you change something here: the
## game and the launcher write the file again when you change a setting there.
## Lines with ## are the program's: it writes them anew. A note of your own, with one #, stays.

## Above each setting: what it does, the values it can have, the one it has without a line, when a
## change in the settings menu of the game counts, and examples. A change in this file counts at
## the next start of the game.
## To change one, change the value after = in the line without #. Each setting can stand here once.
## A line that cannot be read is not used, and its setting has the default. The log of the game, the
## launcher and the settings menu name that line.
## A setting whose line starts with # is not set and has its default: to set it, take the # away.
## To go back to the default, put a # in front of the line. Words in ( ) in a list of values are notes.
";

/// The whole file for `settings` where there was none: every setting under its
/// heading, with what it does, its values and examples ([`items`]).
pub fn render(settings: &Settings) -> String {
    render_over(settings, None, &HashSet::new())
}

/// The file for `settings` in the place of the one that said `old`: only the lines of
/// the settings that are other ones change. The program's words are today's, and
/// the player's notes stay where they are.
fn merged(settings: &Settings, old: &Read) -> String {
    let text = render_over(settings, Some(old), &HashSet::new());
    // A line can mean something else beside a changed one: the size of the counter
    // follows that of the text while it is not set, and 2880p needs an upscaler.
    let read = parse_all(&text).settings;
    let off = |(key, item): &&'static (String, Item)| (item.value(&read) != item.value(settings)).then_some(key.as_str());
    let off: HashSet<&str> = items::all().iter().filter_map(|entry| off(&entry)).collect();
    if off.is_empty() { text } else { render_over(settings, Some(old), &off) }
}

/// [`merged`]; the settings of `written` get a line with their value in any case.
fn render_over(settings: &Settings, old: Option<&Read>, written: &HashSet<&str>) -> String {
    let mut out = String::with_capacity(64 << 10);
    let mut words: Vec<String> = HEAD.lines().map(str::to_owned).collect();
    let mut names: Vec<&str> = items::all().iter().map(|(_, item)| item.section().words().0).collect();
    names.dedup();
    words.push(format!("## In this order: {}.", names.join("; ")));
    words.extend([String::new(), "## The defaults this file was written with: leave this line first".to_owned()]);
    let notes = |key: &str| old.and_then(|old| old.notes.get(key)).map_or(&[][..], Vec::as_slice);
    put(&mut out, &words, notes(DEFAULTS_KEY), &format!("{DEFAULTS_KEY} = {DEFAULTS}"));
    let (mut section, mut group) = (None, None);
    for (key, item) in items::all() {
        words.clear();
        if section != Some(item.section()) {
            section = Some(item.section());
            let (name, notes) = item.section().words();
            words.extend([String::new(), String::new(), format!("## ==== {name} ====")]);
            words.extend(notes.iter().map(|note| format!("## {note}")));
        }
        if group != item.group() {
            group = item.group();
            words.extend(group.iter().flat_map(|name| [String::new(), format!("## ---- {name} ----")]));
        }
        words.push(String::new());
        words.extend(item.comment().iter().map(|line| format!("## {line}")));
        let line = line_of(key, *item, settings, old, written.contains(key.as_str()));
        // One for tests that is not set is its own example.
        if item.is_set(settings) || !line.starts_with('#') {
            words.extend(item.examples().iter().map(|value| format!("## {EXAMPLE}{key} = {value}")));
        }
        put(&mut out, &words, notes(key), &line);
    }
    if let Some(old) = old.filter(|old| !old.apart.is_empty()) {
        out.extend(["\n", OTHERS, "\n"]);
        old.apart.iter().for_each(|line| out.extend([line, "\n"]));
    }
    if !notes("").is_empty() {
        out.push('\n');
        notes("").iter().for_each(|note| out.extend([&note.text, "\n"]));
    }
    out
}

/// The line of the setting `key`: the one it had while its value is the same.
fn line_of(key: &str, item: Item, settings: &Settings, old: Option<&Read>, written: bool) -> String {
    let value = item.value(settings);
    let same = !written && old.is_some_and(|old| item.value(&old.settings) == value);
    let had = old.and_then(|old| Some((old.lines.get(key)?, !old.mute.contains(key))));
    let line = match (had, old.and_then(|old| old.unset.get(key))) {
        (Some((line, true)), _) if same => line.clone(),
        // What the player wrote behind the value stays there.
        (Some((line, _)), _) => format!("{key} = {value}{}", &line[strip_comment(line).trim_end().len()..]),
        (None, Some(line)) if same => line.clone(),
        (None, _) if !item.is_set(settings) => format!("#{key} = {}", item.examples()[0]),
        (None, _) if same => format!("#{key} = {value}"),
        (None, _) => format!("{key} = {value}"),
    };
    line.trim_end().to_owned()
}

/// Writes the program's `words` and under them `line`, with each of the `notes` where it
/// was: under the same words, or right above the line when these are gone.
fn put(out: &mut String, words: &[String], notes: &[Note], line: &str) {
    let mut waiting: Vec<&Note> = notes.iter().collect();
    let mut last: Option<&str> = None;
    for word in words {
        if !word.is_empty() {
            waiting.retain(|note| {
                let here = note.after.as_deref() == last;
                if here {
                    out.extend([&note.text, "\n"]);
                }
                !here
            });
            last = Some(word);
        }
        out.extend([word, "\n"]);
    }
    waiting.iter().for_each(|note| out.extend([&note.text, "\n"]));
    out.extend([line, "\n"]);
}

/// What stands between the `#` and an example. Without the `#` such a line is
/// a key nobody knows, not a setting given twice.
const EXAMPLE: &str = "Example: ";

/// Every setting that is set with its value; of a folder only whether there is one.
fn values(settings: &Settings) -> Vec<(&'static str, String)> {
    let set = items::all().iter().filter(|(_, item)| item.is_set(settings));
    set.map(|(key, item)| match (key.as_str(), item.value(settings)) {
        (key @ "fsr4_dll_dir", folder) if !folder.is_empty() => (key, "own".to_owned()),
        (key, value) => (key, value),
    })
    .collect()
}

fn told(values: impl Iterator<Item = (&'static str, String)>) -> String {
    values.map(|(key, value)| format!("{key}={value}")).collect::<Vec<_>>().join(" ")
}

/// Every setting for the log. A title level left to the title is told with the
/// value its preset ships, when it names one: `title.hair=title(high)`; under
/// "Low video memory" with the one that asks.
pub fn summary(settings: &Settings) -> String {
    told(values(settings).into_iter().map(|(key, value)| {
        let index = key.strip_prefix("title.").filter(|_| value == TITLE_OWN).and_then(knobs::by_key);
        let shipped = index.and_then(|index| {
            let kind = KNOBS[index].kind;
            kind.file_value(settings.asked(index).or_else(|| kind.choice_of_bits(crate::profiles::shipped(index)?))?)
        });
        let value = shipped.map_or(value, |shipped| format!("{TITLE_OWN}({shipped})"));
        (key, value)
    }))
}

/// The settings of `now` that differ from `before`, for the log.
pub fn changes(before: &Settings, now: &Settings) -> String {
    let before = values(before);
    told(values(now).into_iter().filter(|now| !before.contains(now)))
}

/// The keys that `frame_log_key` of an older file at `path` stands for, which
/// the keys file takes over once
/// ([`enginehook_keys::bindings::bring_up_to_date`]). `None`: no such line, or
/// one that cannot be read: the default.
pub fn frame_log_key(path: &Path) -> Option<enginehook_keys::bindings::Keys> {
    use enginehook_keys::bindings::{Keys, key_code};
    let text = std::fs::read_to_string(path).ok()?;
    let pairs = text.lines().filter_map(|line| strip_comment(line).split_once('='));
    let value = pairs.map(|(key, value)| (key.trim(), value.trim())).find(|(key, _)| *key == "frame_log_key")?.1;
    if value == "off" {
        return Some(Keys::default());
    }
    // What that line could name: F1 to F5 and F12. (F6, the default of versions up to
    // v0.1.3, opens Kerosene's menu now.)
    let key = key_code(value).filter(|key| matches!(key, 0x70..=0x74 | 0x7B))?;
    Some(Keys::of(&[key]))
}

/// Reads the file at `path`; a missing file is the defaults (whether the
/// first start is still to be decided is the hub's, [`crate::hub::init`]).
pub fn load(path: &Path) -> Result<Settings, FileError> {
    load_all(path).map(|read| read.settings)
}

/// [`load`], and the lines that are not used. The error is about the whole file.
pub fn load_all(path: &Path) -> Result<Read, FileError> {
    Ok(text_of(path)?.map(|text| parse_all(&text)).unwrap_or_default())
}

/// The text of the file at `path`; `None`: there is none.
fn text_of(path: &Path) -> Result<Option<String>, FileError> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(refused(path, &error)),
    }
}

/// Writes `settings` to the file at `path`. Of one that is there only the lines of
/// the settings that are other ones change ([`merged`]). A copy stays as
/// `.ini.old1`, `.ini.old2`, ... of a file that cannot be read, and of one with
/// a wrong line that makes room for another value.
pub fn save(path: &Path, settings: &Settings) -> Result<(), FileError> {
    let (text, loses) = match text_of(path) {
        Ok(None) => (render(settings), false),
        Ok(Some(old)) => {
            let old = parse_all(&old);
            let makes_room = |key: &String| items::by_key(key).is_some_and(|item| item.value(settings) != item.value(&old.settings));
            (merged(settings, &old), old.older || old.unread.iter().any(makes_room))
        }
        Err(_) => (render(settings), true),
    };
    if loses {
        keep_beside(path)?;
    }
    write(path, text)
}

fn write(path: &Path, text: String) -> Result<(), FileError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| refused(path, &error))?;
    }
    enginehook_contract::durable::save(path, text).map_err(|error| refused(path, &error))
}

fn refused(path: &Path, error: &std::io::Error) -> FileError {
    FileError::Io(format!("{}: {error}", path.display()))
}

/// Copies the file at `path` to the first free of `.ini.old1`, `.ini.old2`, ...
fn keep_beside(path: &Path) -> Result<(), FileError> {
    let copy = || {
        let mut n = 1;
        let mut kept = path.with_extension("ini.old1");
        while kept.try_exists()? {
            n += 1;
            kept = path.with_extension(format!("ini.old{n}"));
        }
        std::fs::copy(path, &kept).map(|_| kept)
    };
    let kept = copy().map_err(|error| refused(path, &error))?;
    tracing::info!("settings: the file as it was stays as {}", kept.file_name().unwrap_or_default().display());
    Ok(())
}

/// Gives a file the words of this build and a line for every setting; `Ok(true)`:
/// it lacked something. Each value means what it meant, what was not set stays so
/// (a line with `#`), and a wrong line stays to be told. A file of an earlier
/// build, whose words cannot be told from the player's, is kept beside the new one.
pub fn bring_up_to_date(path: &Path) -> Result<bool, FileError> {
    let Some(text) = text_of(path)? else { return Ok(false) };
    let read = parse_all(&text);
    let mut today = merged(&read.settings, &read);
    // The keys file may not have taken it over yet ([`frame_log_key`]); the next save drops it.
    let is_it = |line: &&str| strip_comment(line).split_once('=').is_some_and(|(key, _)| key.trim() == "frame_log_key");
    for line in text.lines().filter(is_it) {
        today.extend(["\n## For enginehook-keys.ini, which has this key now\n", line.trim(), "\n"]);
    }
    // Line ends and empty lines are the editor's.
    let filled = |text: &str| -> Vec<String> { text.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_owned).collect() };
    if filled(text.trim_start_matches('\u{feff}')) == filled(&today) {
        return Ok(false);
    }
    if read.older {
        keep_beside(path)?;
    }
    write(path, today).map(|()| true)
}

#[cfg(test)]
mod tests;
