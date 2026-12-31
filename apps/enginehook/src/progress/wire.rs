//! What the launcher and the preparation it started say to each other.
//!
//! Two private pipes, inherited by the child alone. The child writes lines:
//! `enginehook-progress <version>` first, then `at` and `load` lines, at last
//! `done`. The launcher writes `stop`, `skip` or `processors`; the end of its pipe, closed or lost with
//! the launcher itself, means `stop`. The child finds its two handles in a
//! hidden option of its command ([`option`]), which the title's own relaunch
//! leaves out.
//!
//! Both ends are normally the same file. It can be replaced while the launcher
//! is open, so each end names its version, and what is not understood is an
//! error by name, never skipped.

use std::io::{BufRead, BufReader, Read};

use anyhow::{Context, Result, bail, ensure};

use super::load::{Disk, Limit, Load};
use super::{ALONE, CHECK, COMPACT, Note, RECHECK, REPACK, STEPS, Snapshot, Stage};

pub(crate) const VERSION: u32 = 5;
const HELLO: &str = "enginehook-progress";
/// The most bytes of a line, and letters of a name.
const LINE: u64 = 4096;
const NAME: usize = 300;
/// No [`Note`].
const NO_NOTE: &str = "-";

fn same_version(version: &str) -> Result<()> {
    ensure!(
        version == VERSION.to_string(),
        "launcher-channel-version: the program was replaced while the launcher was open. Close the launcher and start it again"
    );
    Ok(())
}

/// The option for the child: `<version>:<progress handle>:<commands handle>`.
pub(crate) fn option(progress: usize, commands: usize) -> String {
    format!("--{}={VERSION}:{progress}:{commands}", enginehook_hle::modules::xgame::LAUNCHER_CHANNEL)
}

/// The handles the [`option`]'s value names: progress, commands.
pub(crate) fn handles(channel: &str) -> Result<(usize, usize)> {
    let mut parts = channel.split(':');
    same_version(parts.next().unwrap_or_default())?;
    let mut handle = || parts.next().and_then(|h| h.parse().ok()).filter(|h| *h != 0).context("launcher-channel-handle: not a handle");
    let both = (handle()?, handle()?);
    ensure!(parts.next().is_none(), "launcher-channel-handle: more than two");
    Ok(both)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Message {
    Hello,
    At(Snapshot),
    /// What the work uses of the PC.
    Load(Load),
    /// The preparation is over: the game starts, or the process ends.
    Done,
}

impl Message {
    /// The line, with its end.
    pub(crate) fn encode(&self) -> String {
        match self {
            Message::Hello => format!("{HELLO} {VERSION}\n"),
            Message::Done => "done\n".to_owned(),
            Message::At(s) => {
                let name: String = s.name.chars().take(NAME).map(|c| if c.is_control() { ' ' } else { c }).collect();
                let skip = u32::from(s.stage.skip);
                let note = s.note.map_or(NO_NOTE, Note::id);
                format!("at\t{}\t{}\t{skip}\t{}\t{}\t{}\t{}\t{}\t{note}\t{name}\n", s.stage.id, s.step, s.index, s.count, s.done, s.total, s.seconds)
            }
            Message::Load(load) => {
                let (letter, busy, read, written) = load.disk.map_or(('-', 0, 0, 0), |d| (d.letter.unwrap_or('?'), d.busy, d.read, d.written));
                let (limit, held) = match load.limit {
                    Limit::Processor => ("processor", 0),
                    Limit::Disk => ("disk", 0),
                    Limit::Memory(held) => ("memory", held),
                    Limit::Programs => ("programs", 0),
                    Limit::Both => ("both", 0),
                    Limit::Other => ("other", 0),
                };
                format!("load\t{}\t{}\t{letter}\t{busy}\t{read}\t{written}\t{limit}\t{held}\n", load.used, load.usable)
            }
        }
    }

    pub(crate) fn decode(line: &str) -> Result<Message> {
        if line == "done" {
            return Ok(Message::Done);
        }
        if let Some(version) = line.strip_prefix(HELLO) {
            same_version(version.trim_start())?;
            return Ok(Message::Hello);
        }
        let message = if line.starts_with("load\t") { load(line).map(Message::Load) } else { at(line).map(Message::At) };
        message.context("launcher-channel-message: not understood")
    }
}

fn at(line: &str) -> Option<Snapshot> {
    let mut parts = line.splitn(11, '\t');
    (parts.next()? == "at").then_some(())?;
    let id = parts.next()?;
    let stage = STEPS.into_iter().chain([COMPACT, CHECK, REPACK, RECHECK]).find(|s| s.id == id)?;
    let step = parts.next()?.parse().ok().filter(|s| *s <= ALONE)?;
    let skip = match parts.next()? {
        "0" => false,
        // Only a stage that may be skipped, in the runs that allow it.
        "1" if stage.skip => true,
        _ => return None,
    };
    let mut number = || parts.next()?.parse::<u64>().ok();
    let [index, count, done, total, seconds] = [number()?, number()?, number()?, number()?, number()?];
    let note = match parts.next()? {
        NO_NOTE => None,
        id => Some(Note::ALL.into_iter().find(|note| note.id() == id)?),
    };
    let name = parts.next()?.to_owned();
    let stage = Stage { skip, ..stage };
    Some(Snapshot { stage, step, name, index: usize::try_from(index).ok()?, count: usize::try_from(count).ok()?, done, total, seconds, note })
}

fn load(line: &str) -> Option<Load> {
    let parts: Vec<&str> = line.split('\t').collect();
    let ["load", used, usable, letter, busy, read, written, limit, held] = parts[..] else { return None };
    let disk = |letter| Some(Disk { letter, busy: busy.parse().ok().filter(|b| *b <= 100)?, read: read.parse().ok()?, written: written.parse().ok()? });
    let disk = match letter {
        "-" => None,
        "?" => Some(disk(None)?),
        _ => Some(disk(Some(letter.parse().ok().filter(char::is_ascii_uppercase)?))?),
    };
    let limit = match limit {
        "processor" => Limit::Processor,
        "disk" => Limit::Disk,
        "memory" => Limit::Memory(held.parse().ok()?),
        "programs" => Limit::Programs,
        "both" => Limit::Both,
        "other" => Limit::Other,
        _ => return None,
    };
    Some(Load { used: used.parse().ok()?, usable: usable.parse().ok()?, disk, limit })
}

/// What the launcher asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Stop,
    Skip,
    /// The processors the work may use; `None`: automatic.
    Processors(Option<u16>),
}

const PROCESSORS: &str = "processors ";
const AUTO: &str = "auto";

impl Command {
    pub(crate) fn line(self) -> String {
        match self {
            Command::Stop => "stop\n".to_owned(),
            Command::Skip => "skip\n".to_owned(),
            Command::Processors(None) => format!("{PROCESSORS}{AUTO}\n"),
            Command::Processors(Some(n)) => format!("{PROCESSORS}{n}\n"),
        }
    }

    pub(crate) fn decode(line: &str) -> Result<Command> {
        match line {
            "stop" => Ok(Command::Stop),
            "skip" => Ok(Command::Skip),
            _ => match line.strip_prefix(PROCESSORS).map(|n| (n, n.parse())) {
                Some((AUTO, _)) => Ok(Command::Processors(None)),
                Some((_, Ok(n))) if n > 0 => Ok(Command::Processors(Some(n))),
                _ => bail!("launcher-channel-command: not understood"),
            },
        }
    }
}

/// The lines of one end.
pub(crate) struct Lines<R>(BufReader<R>);

impl<R: Read> Lines<R> {
    pub(crate) fn of(from: R) -> Self {
        Lines(BufReader::new(from))
    }

    /// The next whole line, without its end. `None`: the other end is gone,
    /// perhaps in the middle of a line.
    pub(crate) fn next(&mut self) -> Result<Option<String>> {
        let mut line = Vec::new();
        // A pipe whose writer is gone reads as its end.
        let read = (&mut self.0).take(LINE).read_until(b'\n', &mut line);
        if read.is_err() || line.pop() != Some(b'\n') {
            ensure!((line.len() as u64) < LINE - 1, "launcher-channel-message: a line without an end");
            return Ok(None);
        }
        String::from_utf8(line).map(Some).context("launcher-channel-message: not text")
    }
}

#[cfg(test)]
#[path = "wire_tests.rs"]
mod tests;
