//! The part of the Mods page about mods with their own code
//! ([`crate::code_mods`]): one switch for all of them, one for each file, and
//! the question before either goes on. "No" is where the hands are when the
//! question opens; turning off asks nothing.
//!
//! The launcher reads the files and never loads one.

use std::path::Path;

use anyhow::{Result, anyhow};

use super::super::canvas::{Fit, Rect};
use super::super::palette as p;
use super::super::scene::{BODY, Button, HEAD, Id, SMALL, STRONG, Scene};
use super::page::{LINE, SWITCH, cut, lines};
use super::{Code, Mods, Press, plain, words};
use crate::code_mods::{self, consent::Consent, file, signature};

pub(super) struct Seen {
    pub on: bool,
    /// The list of what is allowed does not open.
    unreadable: bool,
    /// EngineHook runs as administrator.
    elevated: bool,
    pub files: Vec<CodeFile>,
}

/// One file as it was read.
pub(super) struct CodeFile {
    name: String,
    /// What was read of it, or why it can never be loaded.
    what: Result<Facts, String>,
    allowed: bool,
    /// Another file of this name was allowed.
    changed: bool,
}

#[derive(Clone)]
pub(super) struct Facts {
    hash: String,
    size: u64,
    signature: signature::Signature,
}

impl Seen {
    pub fn can_switch(&self, at: usize) -> bool {
        self.on && self.files.get(at).is_some_and(|file| file.what.is_ok())
    }
}

/// What waits for the player's answer. The file is the one the question shows:
/// one that changes meanwhile is not the one that was allowed.
pub(super) enum Question {
    All,
    File { at: usize, name: String, facts: Facts },
}

pub(super) fn look(data_dir: &Path) -> Seen {
    let mods_dir = data_dir.join(enginehook_mods::DIR);
    let consent = Consent::read(data_dir);
    let unreadable = consent.is_err();
    let consent = consent.unwrap_or_default();
    let read = |name: String| {
        let what = file::hold(&mods_dir, &name).map(|held| Facts { signature: signature::of(&held), hash: held.hash, size: held.size });
        let allowed = what.as_ref().is_ok_and(|facts| consent.allows(&name, &facts.hash));
        CodeFile { changed: !allowed && consent.knows(&name), allowed, what, name }
    };
    Seen { on: consent.on, unreadable, elevated: file::is_elevated(), files: code_mods::list(&mods_dir).into_iter().map(read).collect() }
}

impl Mods {
    /// The control that opened the question in sight.
    pub fn asked_by(&self) -> Option<Press> {
        self.question.as_ref().map(|question| match question {
            Question::All => Press::Code(Code::All),
            Question::File { at, .. } => Press::Code(Code::File(*at)),
        })
    }

    pub fn no_question(&mut self) {
        self.question = None;
    }

    pub(super) fn press_code(&mut self, press: Code) -> Result<()> {
        let question = self.question.take();
        let Some(seen) = &mut self.seen else { return Ok(()) };
        // What the player allowed may have been changed by another launcher; a
        // list that does not open is begun anew, with nothing allowed.
        let mut consent = Consent::read(&seen.data_dir).unwrap_or_default();
        match (press, question) {
            (Code::All | Code::AllSwitch, _) if !seen.code.on => {
                self.question = Some(Question::All);
                return Ok(());
            }
            (Code::All | Code::AllSwitch, _) => consent.on = false,
            (Code::File(at) | Code::FileSwitch(at), _) => {
                let Some(file) = seen.code.files.get(at).filter(|_| seen.code.on) else { return Ok(()) };
                let Ok(facts) = &file.what else { return Ok(()) };
                if !file.allowed {
                    self.question = Some(Question::File { at, name: file.name.clone(), facts: facts.clone() });
                    return Ok(());
                }
                consent.forbid(&file.name);
            }
            (Code::Yes, Some(Question::All)) => consent.on = true,
            (Code::Yes, Some(Question::File { name, facts, .. })) => consent.allow(&name, &facts.hash),
            (Code::Yes | Code::No, _) => return Ok(()),
        }
        consent.save(&seen.data_dir).map_err(|why| anyhow!(why))?;
        // At once; the next reading says the rest.
        seen.code.on = consent.on;
        seen.code.unreadable = false;
        for file in &mut seen.code.files {
            file.allowed = file.what.as_ref().is_ok_and(|facts| consent.allows(&file.name, &facts.hash));
            file.changed &= consent.knows(&file.name) && !file.allowed;
        }
        self.fresh = false;
        Ok(())
    }
}

/// A row with a switch, from the top of `at` on: its name, lines of small
/// text, each with its colour, and what the switch shows. Where it ends comes back.
fn row(s: &mut Scene, press: Code, switch: Code, at: Rect, name: &str, texts: &[(String, p::Colour)], on: Option<(bool, bool)>) -> i32 {
    let (x, y, w) = (at.x + 14, at.y, at.w - 14 - SWITCH - 32);
    let counts: Vec<i32> = texts.iter().map(|(text, _)| lines(text, w)).collect();
    let area = Rect { h: 36 + counts.iter().map(|count| LINE * count + 3).sum::<i32>() + 10, ..at };
    let id = Id::Mods(Press::Code(press));
    s.fill(Rect::new(at.x + 12, y, at.w - 24, 1), 0, p::RAISED);
    s.target(id, area, true, true);
    s.text(Rect::new(x, y + 11, w, 20), cut(name, w, 13), STRONG, Fit::Left, p::TEXT);
    let mut below = y + 34;
    for ((text, colour), count) in texts.iter().zip(&counts) {
        s.text(Rect::new(x, below, w, LINE * count + 2), text.as_str(), SMALL, Fit::Wrap, *colour);
        below += LINE * count + 3;
    }
    if let Some((on, usable)) = on {
        s.switch(Id::Mods(Press::Code(switch)), Rect::new(area.right() - SWITCH - 12, y + 13, SWITCH, 32), on, usable);
    }
    s.ring(id, area.inset(5), 6);
    area.bottom()
}

/// The switch for all and the files, under the other mods.
pub(super) fn rows(seen: &Seen, s: &mut Scene, at: Rect) -> i32 {
    let mut about = vec![(words::code_about().to_owned(), p::DIM)];
    if seen.unreadable {
        about.push((words::code_unreadable().to_owned(), p::WARNING));
    }
    if seen.elevated {
        about.push((words::code_elevated().to_owned(), p::WARNING));
    }
    let mut y = row(s, Code::All, Code::AllSwitch, at, words::code_title(), &about, Some((seen.on, true)));
    for (i, file) in seen.files.iter().enumerate() {
        let mut texts = Vec::new();
        match &file.what {
            Ok(facts) => {
                texts.push((format!("{}. {}", words::size(facts.size), signed(&facts.signature)), p::DIM));
                texts.push(match (seen.on, file.allowed, file.changed) {
                    (false, ..) => (words::code_all_off().to_owned(), p::DIM),
                    (_, true, _) => (words::code_allowed().to_owned(), p::GOOD),
                    (_, _, true) => (words::code_changed().to_owned(), p::WARNING),
                    _ => (words::code_not_allowed().to_owned(), p::DIM),
                });
            }
            Err(why) => texts.push((words::code_never(&plain(why)), p::WARNING)),
        }
        let switch = file.what.is_ok().then_some((file.allowed && seen.on, seen.on));
        y = row(s, Code::File(i), Code::FileSwitch(i), Rect { y, ..at }, &plain(&file.name), &texts, switch);
    }
    y
}

fn signed(signature: &signature::Signature) -> String {
    match signature {
        signature::Signature::None => words::not_signed().to_owned(),
        signature::Signature::Good(who) => words::signed_by(&cut(&plain(who), 300, 10)),
        signature::Signature::Bad => words::badly_signed().to_owned(),
    }
}

/// The question, in place of the list. The answer that allows is on the left,
/// away from every switch: a second click of a double click never meets it.
pub(super) fn ask(question: &Question, s: &mut Scene, area: Rect) {
    s.text(Rect::new(area.x, area.y, area.w, 36), words::title(), HEAD, Fit::Left, p::TEXT);
    let (title, yes) = match question {
        Question::All => (words::ask_all(), words::yes_all()),
        Question::File { .. } => (words::ask_file(), words::yes_file()),
    };
    let w = area.w - 48;
    let mut texts: Vec<(String, p::Colour)> = Vec::new();
    if let Question::File { name, facts, .. } = question {
        texts.push((words::file_named(&cut(&plain(name), w - 60, 11)), p::TEXT));
        texts.push((format!("{}. {}", words::size(facts.size), signed(&facts.signature)), p::TEXT));
        // In two halves: a line holds no 64 letters at every scale.
        let (first, second) = facts.hash.split_at(32);
        texts.push((format!("SHA-256: {first} {second}"), p::DIM));
    }
    texts.push((words::danger().to_owned(), p::WARNING));
    texts.push((words::danger_advice().to_owned(), p::TEXT));
    texts.push((if matches!(question, Question::All) { words::then_each() } else { words::then_this() }.to_owned(), p::DIM));
    let counts: Vec<i32> = texts.iter().map(|(text, _)| lines(text, w * 12 / 13)).collect();
    let step = LINE + 2;
    let height = 58 + counts.iter().map(|count| step * count + 10).sum::<i32>() + 58;
    let card = Rect::new(area.x, area.y + 56, area.w, height);
    s.card(card);
    s.frame(card, 8, 1, p::WARNING);
    s.state(Rect::new(card.x + 24, card.y + 18, w, 24), title, p::WARNING);
    let mut y = card.y + 58;
    for ((text, colour), count) in texts.iter().zip(&counts) {
        s.text(Rect::new(card.x + 24, y, w, step * count + 2), text.as_str(), BODY, Fit::Wrap, *colour);
        y += step * count + 10;
    }
    let button = |x: i32, w: i32| Rect::new(x, card.bottom() - 50, w, 34);
    s.button(Id::Mods(Press::Code(Code::Yes)), button(card.x + 24, 250), yes, Button::Plain, true, true);
    s.button(Id::Mods(Press::Code(Code::No)), button(card.right() - 24 - 170, 170), words::no(), Button::Main, true, true);
}

#[cfg(test)]
pub(super) mod tests;
