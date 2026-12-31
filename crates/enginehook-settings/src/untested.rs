//! Which of the title's graphics settings a game would start with that nobody
//! tested: those whose value in force is not the one the title ships. The
//! launcher asks this before Play, the log says it at each start, and both
//! menus take their marks from here: this is the only place that says what was
//! tested.

use enginehook_text::{m, t};

use crate::group::Group;
use crate::knobs::KNOBS;
use crate::model::{Field, Settings};
use crate::profiles::{self, Profile, RUNNING};

/// The one preset that was tested: what the title ships here. Everything with
/// other values is experimental.
pub const TESTED: Profile = RUNNING;

/// How far a whole preset was tried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tried {
    /// [`TESTED`], under its own name or as the default.
    Tested,
    /// Another name for the same values.
    Alike,
    Experimental,
}

impl Tried {
    /// The word a menu shows with the preset's name.
    pub fn label(self) -> &'static str {
        match self {
            Tried::Tested => t::F10_TRIED_TESTED.get(),
            Tried::Alike => enginehook_text::kept(m::f10_tried_as(TESTED.label())),
            Tried::Experimental => t::F10_TRIED_EXPERIMENTAL.get(),
        }
    }
}

/// How far each choice of a preset's row was tried, in the order of
/// [`Settings::choices`]. The preset's values decide, not what else is set.
pub fn tried(field: Field) -> Vec<Tried> {
    let of = |choice: &Settings| match choice.untested() {
        Some(_) => Tried::Experimental,
        None if choice.console_profile.is_none_or(|profile| profile == TESTED) => Tried::Tested,
        None => Tried::Alike,
    };
    Settings::default().choices(field).iter().map(of).collect()
}

/// The line at the top of the graphics settings.
pub fn heading() -> String {
    m::f10_experimental(TESTED.label())
}

/// Whether the row of `field` carries the mark "Experimental": every setting of
/// the two graphics pages that asks the title for another picture, sound or
/// world, at any value, for the choices beside the title's own were never all
/// tested. The presets say it by name ([`tried`]); the screen effects are only
/// left out of the picture.
pub fn marked(field: Field) -> bool {
    match field {
        Field::Title(index) => KNOBS.get(index).is_some_and(|knob| knob.state.adjustable()),
        Field::LowVideoMemory
        | Field::TextureDetail
        | Field::GrassDistance
        | Field::WorldDistances
            | Field::Speed(_)
            => true,
        _ => false,
    }
}

/// What differs from the title's own graphics.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Untested {
    /// The rows of [`KNOBS`]; never empty.
    pub rows: Vec<usize>,
    /// The preset they are, when they are all of one.
    pub preset: Option<Profile>,
}

impl Untested {
    /// For the log: `preset=ps5-pro rows=hair hair_memory`.
    pub fn told(&self) -> String {
        let rows: Vec<&str> = self.rows.iter().map(|index| KNOBS[*index].key).collect();
        format!("preset={} rows={}", self.preset.map_or("none", Profile::key), rows.join(" "))
    }
}

impl Settings {
    /// Whether title setting `index` has another value in the game than in the
    /// tested preset.
    pub fn experimental(&self, index: usize) -> bool {
        let counts = KNOBS.get(index).is_some_and(|knob| knob.state.adjustable() && knob.group != Group::Audio);
        counts && self.title[index].is_some() && profiles::in_force(index, self.title[index]) != profiles::in_force(index, None)
    }

    /// Whether the row of `field` holds something nobody tested: a title setting
    /// off the tested preset, or one of the port's own that makes the title's
    /// graphics simpler or its streets emptier.
    pub fn off_tested(&self, field: Field) -> bool {
        match field {
            Field::Title(index) => self.experimental(index),
            _ => marked(field) && self.changed(field),
        }
    }

    /// How far these settings are from the tested preset, for the end of
    /// [`heading`].
    pub fn from_tested(&self) -> String {
        m::f10_experimental_now(self.untested().map_or(0, |untested| untested.rows.len()))
    }

    /// The title's graphics that are not as the title ships them; `None`: all
    /// are. The value in force decides, not the way it was chosen. The port's
    /// own settings and the title's sound do not count, nor a row this version
    /// does nothing with.
    pub fn untested(&self) -> Option<Untested> {
        let rows: Vec<usize> = (0..KNOBS.len()).filter(|index| self.experimental(*index)).collect();
        (!rows.is_empty()).then(|| Untested { preset: self.profile(), rows })
    }

    /// Gives the rows of [`Settings::untested`] back to the title, and only
    /// those.
    pub fn leave_untested(&mut self) {
        let Some(untested) = self.untested() else { return };
        for index in untested.rows {
            self.title[index] = None;
        }
        self.console_profile = None;
    }
}

#[cfg(test)]
mod tests;
