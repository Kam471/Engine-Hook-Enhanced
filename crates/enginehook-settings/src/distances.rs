//! How far the title shows its detailed grass, ground and surroundings (seam
//! `policy/title-distances`). The lower steps are the title's own numbers for
//! the Xbox Series S, or half way there.

use enginehook_text::t;

use crate::profiles::Profile;

/// How far the grass reaches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GrassDistance {
    /// The title's own: nothing is written.
    #[default]
    Title,
    /// Half way between the title's own and the Series S number.
    Between,
    SeriesS,
}

impl GrassDistance {
    pub const ALL: [GrassDistance; 3] = [GrassDistance::SeriesS, GrassDistance::Between, GrassDistance::Title];

    /// The value in the settings file.
    pub const fn key(self) -> &'static str {
        match self {
            GrassDistance::Title => "title",
            GrassDistance::Between => "between",
            GrassDistance::SeriesS => "series-s",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GrassDistance::Title => t::COMMON_DEFAULT.get(),
            GrassDistance::Between => t::F10_VALUE_BETWEEN.get(),
            GrassDistance::SeriesS => Profile::SeriesS.label(),
        }
    }
}

/// How far the detailed models of the ground and the surroundings reach.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorldDistances {
    /// The title's own: nothing is written.
    #[default]
    Title,
    SeriesS,
}

impl WorldDistances {
    pub const ALL: [WorldDistances; 2] = [WorldDistances::SeriesS, WorldDistances::Title];

    /// The value in the settings file.
    pub const fn key(self) -> &'static str {
        match self {
            WorldDistances::Title => "title",
            WorldDistances::SeriesS => "series-s",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WorldDistances::Title => t::COMMON_DEFAULT.get(),
            WorldDistances::SeriesS => Profile::SeriesS.label(),
        }
    }
}

/// Both choices, as the seam reads them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Distances {
    pub grass: GrassDistance,
    pub world: WorldDistances,
}

impl Distances {
    /// Both in one byte; 0 is the title's own.
    pub const fn code(self) -> u8 {
        self.grass as u8 | (self.world as u8) << 4
    }

    /// The choices of [`Distances::code`]; an unknown code is the title's own.
    pub const fn of_code(code: u8) -> Distances {
        let grass = match code & 0xF {
            1 => GrassDistance::Between,
            2 => GrassDistance::SeriesS,
            _ => GrassDistance::Title,
        };
        let world = if code >> 4 == 1 { WorldDistances::SeriesS } else { WorldDistances::Title };
        Distances { grass, world }
    }
}

#[cfg(test)]
mod tests;
