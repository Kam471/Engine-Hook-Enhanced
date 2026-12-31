//! Every text of the Achievements page ([`super::super::words`] has the other pages').

use enginehook_hle::modules::achievements::store::Fault;
use enginehook_settings::achievements::Grade;

/// room: 22
pub(in super::super) fn rail() -> &'static str {
    "Achievements"
}

/// The launcher has one language so far.
pub(super) const LANGUAGE: enginehook_text::Lang = enginehook_text::Lang::En;

pub(super) fn count((unlocked, all): (usize, usize), (score, most): (u32, u32)) -> String {
    format!("{unlocked} of {all} unlocked \u{B7} {score} of {most} G")
}

/// room: 8
pub(super) fn score(score: u32) -> String {
    format!("{score} G")
}

/// room: 16
pub(super) fn grade(grade: Grade, unlocked: usize, all: usize) -> String {
    format!("{} {unlocked}/{all}", grade.label().of(LANGUAGE))
}

/// room: 26
pub(super) fn show() -> &'static str {
    "Show hidden achievements"
}

/// room: 26
pub(super) fn cover() -> &'static str {
    "Cover the hidden ones"
}

pub(super) fn ask() -> &'static str {
    "Show the hidden achievements?"
}

pub(super) fn ask_about() -> &'static str {
    "Their names and what to do for them tell parts of the story before you play them. You can cover them again at any time."
}

/// room: 26
pub(super) fn show_all() -> &'static str {
    "Show them"
}

/// room: 20
pub(super) fn keep() -> &'static str {
    "Keep them hidden"
}

pub(super) fn about() -> &'static str {
    "Unlocked in the game and kept on this PC: nothing is sent, and a new game takes none away."
}

/// room: 14
pub(super) fn locked() -> &'static str {
    "Locked"
}

/// The day it was unlocked, or found in a save that had it.
/// room: 42
pub(super) fn since(day: &str, found: bool) -> String {
    if found { format!("Found in your save on {day}") } else { format!("Unlocked on {day}") }
}

pub(super) fn percent(percent: u8) -> String {
    format!("{percent}%")
}

pub(super) fn damaged(line: usize) -> String {
    format!("The achievements file is damaged from line {line} on. At its next start the game puts a copy aside and goes on with what can be read, shown here.")
}

pub(super) fn unreadable(why: &Fault) -> String {
    format!("The achievements cannot be shown, and their file is left as it is. {why}")
}
