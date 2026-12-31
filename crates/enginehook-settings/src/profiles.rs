//! The consoles' own settings as one quick choice.
//!
//! The values are the title's own for each console, a fixed table
//! (`profiles_table.rs`), and one preset made by a player.

use crate::knobs::{KNOB_COUNT, KNOBS};
use crate::model::Settings;

#[path = "profiles_table.rs"]
mod table;

/// A console the title has a preset for. Feroz's idea of one is no longer
/// offered ([`Profile::OFFERED`]): its table stays for what older settings files
/// hold ([`Settings::retire_profile`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    SeriesS,
    SeriesX,
    Ps5,
    Ps5Pro,
    /// The PS5 Pro Preset Loader's idea of that console, by Feroz (not offered).
    Ps5ProFeroz,
}

/// The console the title runs as here: its preset is what "Title's own" means.
pub const RUNNING: Profile = Profile::SeriesX;

impl Profile {
    pub const ALL: [Profile; 5] = [Profile::SeriesS, Profile::SeriesX, Profile::Ps5, Profile::Ps5Pro, Profile::Ps5ProFeroz];

    /// What the menus offer.
    pub const OFFERED: [Profile; 4] = [Profile::SeriesS, Profile::SeriesX, Profile::Ps5, Profile::Ps5Pro];

    pub const fn label(self) -> &'static str {
        match self {
            Profile::SeriesS => "Xbox Series S",
            Profile::SeriesX => "Xbox Series X",
            Profile::Ps5 => "PS5",
            Profile::Ps5Pro => "PS5 Pro",
            Profile::Ps5ProFeroz => "PS5 Pro (Feroz)",
        }
    }

    /// The settings file's value.
    pub const fn key(self) -> &'static str {
        match self {
            Profile::SeriesS => "series-s",
            Profile::SeriesX => "series-x",
            Profile::Ps5 => "ps5",
            Profile::Ps5Pro => "ps5-pro",
            Profile::Ps5ProFeroz => "ps5-pro-feroz",
        }
    }

    /// The choice of each row that can be set, by [`KNOBS`] index; `None`: the
    /// console's preset does not name it, so it stays the title's own. A row
    /// whose value is not one of its choices is left out.
    pub fn choices(self) -> Vec<(usize, Option<u8>)> {
        let rows = KNOBS.iter().enumerate().filter(|(_, knob)| knob.state.adjustable());
        rows.filter_map(|(index, knob)| match value(self, index) {
            None => Some((index, None)),
            Some(bits) => knob.kind.choice_of_bits(bits).map(|choice| (index, Some(choice))),
        })
        .collect()
    }

    /// The rows the console's preset names that [`Settings::set_profile`] leaves
    /// alone: this version does nothing with them, or the value is not one of
    /// the row's choices. A row another setting of ours decides is not one.
    pub fn left_out(self) -> Vec<usize> {
        let rows = KNOBS.iter().enumerate().filter(|(_, knob)| !matches!(knob.state, crate::group::State::Elsewhere(..)));
        rows.filter(|(index, knob)| {
            value(self, *index).is_some_and(|bits| !knob.state.adjustable() || knob.kind.choice_of_bits(bits).is_none())
        })
        .map(|(index, _)| index)
        .collect()
    }
}

/// The table's rows by [`KNOBS`] index.
static BY_KNOB: [[Option<u32>; Profile::ALL.len()]; KNOB_COUNT] = with_feroz(by_knob(table::ROWS), table::FEROZ);

/// Puts each row where its setting is, found by name. A name no setting has
/// stops the build (the index runs past the end).
const fn by_knob(rows: &[table::Row]) -> [[Option<u32>; Profile::ALL.len()]; KNOB_COUNT] {
    let mut out = [[None; Profile::ALL.len()]; KNOB_COUNT];
    let mut row = 0;
    while row < rows.len() {
        let mut index = 0;
        while !same(KNOBS[index].key.as_bytes(), rows[row].0.as_bytes()) {
            index += 1;
        }
        let [s, x, ps5, pro] = rows[row].1;
        out[index] = [s, x, ps5, pro, None];
        row += 1;
    }
    out
}

/// [`by_knob`] with the last column, whose rows are a list of their own.
const fn with_feroz(mut out: [[Option<u32>; Profile::ALL.len()]; KNOB_COUNT], rows: &[(&str, u32)]) -> [[Option<u32>; Profile::ALL.len()]; KNOB_COUNT] {
    let mut row = 0;
    while row < rows.len() {
        let mut index = 0;
        while !same(KNOBS[index].key.as_bytes(), rows[row].0.as_bytes()) {
            index += 1;
        }
        out[index][Profile::Ps5ProFeroz as usize] = Some(rows[row].1);
        row += 1;
    }
    out
}

const fn same(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut at = 0;
    while at < a.len() {
        if a[at] != b[at] {
            return false;
        }
        at += 1;
    }
    true
}

/// The raw value `profile`'s preset gives row `index`; `None`: it does not name
/// it.
fn value(profile: Profile, index: usize) -> Option<u32> {
    BY_KNOB.get(index)?[profile as usize]
}

/// The value the title's preset for this console gives row `index`; `None` when
/// it names none.
pub fn shipped(index: usize) -> Option<u32> {
    value(RUNNING, index)
}

/// The value row `index` has in the game with `choice`: the choice's, else what
/// the title ships for it. Of values that do the same it is the one a choice
/// stores. `None`: left to the title, and no table names what that is.
pub(crate) fn in_force(index: usize, choice: Option<u8>) -> Option<u32> {
    let knob = &KNOBS[index];
    let bits = choice.and_then(|choice| knob.kind.bits(choice)).or_else(|| shipped(index)).or(knob.own).or_else(|| knob.kind.noted_default())?;
    Some(knob.kind.choice_of_bits(bits).and_then(|choice| knob.kind.bits(choice)).unwrap_or(bits))
}

impl Settings {
    /// Sets every row that can be set to what `profile`'s console runs, and a
    /// row its preset does not name to the title's own. Resolution, frame cap
    /// and every other setting of the port stay. Answers the rows the preset
    /// names that could not be set ([`Profile::left_out`]).
    pub fn set_profile(&mut self, profile: Profile) -> Vec<usize> {
        for (index, choice) in profile.choices() {
            // (What the title ships is no choice of soft shadows: [`Settings::asked`].)
            let own = KNOBS[index].key == crate::knobs::SOFT_SHADOWS && in_force(index, choice) == shipped(index);
            self.title[index] = choice.filter(|_| !own);
        }
        self.console_profile = Some(profile);
        profile.left_out()
    }

    /// The console these settings are the same as: the chosen one while its rows
    /// match, else the first that does. `None`: none of them.
    pub fn profile(&self) -> Option<Profile> {
        let chosen = self.console_profile.into_iter();
        chosen.chain([RUNNING]).chain(Profile::OFFERED).find(|profile| self.is_like(*profile))
    }

    /// A settings file with a preset that is no longer offered: each row that is
    /// still as the preset set it goes to what [`RUNNING`] has; what the player
    /// changed by hand since stays. Answers the rows that changed.
    pub(crate) fn retire_profile(&mut self) -> Vec<usize> {
        let Some(old) = self.console_profile.filter(|profile| !Profile::OFFERED.contains(profile)) else { return Vec::new() };
        let mut fresh = self.clone();
        fresh.set_profile(RUNNING);
        let as_set = |(index, set): &(usize, Option<u8>)| self.title[*index] == *set && self.title[*index] != fresh.title[*index];
        let rows: Vec<usize> = old.choices().iter().filter(|row| as_set(row)).map(|(index, _)| *index).collect();
        for index in &rows {
            self.title[*index] = fresh.title[*index];
        }
        self.console_profile = Some(RUNNING);
        rows
    }

    /// A row left to the title counts as what the title ships for it.
    fn is_like(&self, profile: Profile) -> bool {
        profile.choices().into_iter().all(|(index, choice)| in_force(index, self.title[index]) == in_force(index, choice))
    }
}

#[cfg(test)]
#[path = "profiles_tests.rs"]
mod tests;
