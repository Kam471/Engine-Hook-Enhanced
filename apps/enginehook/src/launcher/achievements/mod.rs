//! The page of the achievements: all of them, and which are unlocked since when, from the file
//! the game's run writes (`enginehook_hle::modules::achievements`). It only reads.

use std::path::Path;

use enginehook_hle::modules::achievements::store::{self, Entries};
use enginehook_settings::achievements::{ALL, Achievement, Grade};

pub(super) mod page;
#[cfg(test)]
pub(super) mod tests;
pub(super) mod words;

/// What can be focused on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Press {
    /// An achievement, by its place in the list.
    Tile(usize),
    /// Shows the hidden ones, which it asks about, or covers them again.
    Hidden,
    /// The two answers to the question.
    Show,
    Keep,
}

/// What the file held when the launcher last came to the front.
#[derive(Clone, Debug, Default)]
pub(super) struct Achievements {
    pub entries: Entries,
    /// Why there is nothing, or not all: a sentence for the page.
    pub fault: Option<String>,
    /// The question whether to show the hidden ones waits for its answer.
    pub asks: bool,
}

impl Achievements {
    pub fn load(data: &Path) -> Achievements {
        // Which title runs, only the game's start knows.
        match store::read(&enginehook_host::layout::achievements(data), None, crate::ACHIEVEMENTS) {
            Ok(reading) => Achievements { entries: reading.entries, fault: reading.damaged.map(words::damaged), asks: false },
            Err(why) => Achievements { entries: Entries::new(), fault: Some(words::unreadable(&why)), asks: false },
        }
    }

    fn has(&self, known: &Achievement) -> bool {
        self.entries.get(&known.id).is_some_and(|p| p.unlocked.is_some())
    }

    fn unlocked(&self) -> usize {
        ALL.iter().filter(|known| self.has(known)).count()
    }

    fn score(&self) -> u32 {
        ALL.iter().filter(|known| self.has(known)).map(|known| known.score).sum()
    }

    /// The unlocked ones of a grade, and all of it.
    fn of(&self, grade: Grade) -> (usize, usize) {
        let all = || ALL.iter().filter(|known| known.grade == grade);
        (all().filter(|known| self.has(known)).count(), all().count())
    }
}
