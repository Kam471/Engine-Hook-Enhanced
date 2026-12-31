//! How the two interfaces (the F10 menu and the launcher) sort and mark the
//! settings of [`crate::knobs::KNOBS`]: the group a setting is listed under,
//! and what the running title does with it.

use enginehook_text::{Text, t};

use crate::model::Field;

/// The heading a setting is listed under. The order here is the order shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    /// How far things and their textures keep their detail.
    Distances,
    /// Light, shadows, ray tracing and fog.
    Light,
    Water,
    /// People, their hair, and what the camera does with the picture.
    People,
    /// The port's own switches of [`crate::effects`]; no title setting.
    ScreenEffects,
    /// The title's artificial intelligence and its physics.
    Behaviour,
    Audio,
    /// The graphics card's own work, screen and window.
    System,
}

impl Group {
    pub const ALL: [Group; 8] = [
        Group::Distances,
        Group::Light,
        Group::Water,
        Group::People,
        Group::ScreenEffects,
        Group::Behaviour,
        Group::Audio,
        Group::System,
    ];

    pub fn label(self) -> &'static str {
        self.name().get()
    }

    pub(crate) const fn name(self) -> Text {
        match self {
            Group::Distances => t::F10_GROUP_DISTANCES,
            Group::Light => t::F10_GROUP_LIGHT,
            Group::Water => t::F10_GROUP_WATER,
            Group::People => t::F10_GROUP_PEOPLE,
            Group::ScreenEffects => t::F10_GROUP_SCREEN_EFFECTS,
            Group::Behaviour => t::F10_GROUP_BEHAVIOUR,
            Group::Audio => t::F10_GROUP_AUDIO,
            Group::System => t::F10_GROUP_SYSTEM,
        }
    }
}

/// Where a setting is shown ([`crate::order`] says which is where).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// Those that change the picture, the speed or the video memory most.
    Graphics,
    /// The first section of the Advanced page: the others that work.
    Advanced,
    /// Its second section, closed at first: without a known effect, in doubt,
    /// or set by another row.
    Unsupported,
}

/// What the running title does with a setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// The title reads it.
    Works,
    /// The title reads it, and our trials showed no difference: it can be set.
    /// Not the same as [`State::NoEffect`], which is proven. The text says
    /// so, one menu line.
    Unseen(Text),
    /// This version of the title does nothing with it: shown, not changed. The
    /// text says why, one menu line.
    NoEffect(Text),
    /// The port's own setting decides this: selecting the row leads there. The
    /// text says so, one menu line.
    Elsewhere(Field, Text),
    /// It cannot be changed. The text says why, one menu line.
    Locked(Text),
}

impl State {
    /// Whether the user can choose a value.
    pub const fn adjustable(self) -> bool {
        matches!(self, State::Works | State::Unseen(_))
    }

    /// Why the row is not an ordinary one, one menu line.
    pub fn why(self) -> Option<&'static str> {
        match self {
            State::Works => None,
            State::Unseen(why)
            | State::NoEffect(why)
            | State::Elsewhere(_, why)
            | State::Locked(why) => Some(why.get()),
        }
    }
}
