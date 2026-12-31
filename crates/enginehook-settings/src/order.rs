//! What stands on which page of the two menus, and in what order. The Graphics page is a
//! list of its own: the rows that change the picture, the speed or the video
//! memory most, the title's and the port's side by side. What it does not name
//! is on the Advanced page, or in its closed section.

use crate::effects::Effect;
use crate::group::{Group, Page, State};
use crate::knobs::{self, KNOBS, Knob};
use crate::menu::Row;
use crate::model::Field;
use crate::speed::SpeedKnob;

/// A row of [`GRAPHICS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// A setting of the title, by its key.
    Title(&'static str),
    /// One of the port's own.
    Own(Field),
}

use Place::{Own, Title};

/// The Graphics page under its console profiles and presets.
const GRAPHICS: &[(Group, &[Place])] = &[
    (
        Group::Distances,
        &[
            Title(knobs::DRAW_DISTANCE),
            Own(Field::GrassDistance),
            Own(Field::WorldDistances),
            Title("trees"),
            Title("terrain"),
            Title("imposters"),
            Own(Field::TextureDetail),
            Title("texture_streaming"),
            Title(knobs::ANISOTROPY),
            Own(Field::Speed(SpeedKnob::TextureSharpness)),
            Own(Field::Speed(SpeedKnob::DrivingTextures)),
            Own(Field::Speed(SpeedKnob::CarDetail)),
            Own(Field::Speed(SpeedKnob::SmootherLod)),
        ],
    ),
    (
        Group::Light,
        &[
            Title("global_illumination"),
            Title(knobs::SUN_CASCADES),
            Title("local_light_maps"),
            Title("rt_sun"),
            Title("rt_local"),
            Title("ambient_lighting"),
            Title("volumetrics_raymarch"),
            Own(Field::Speed(SpeedKnob::SteadySun)),
            Own(Field::Speed(SpeedKnob::FarShadows)),
        ],
    ),
    (Group::Water, &[Title("planar_reflections"), Title("water_waves"), Title("water_simulation"), Own(Field::Speed(SpeedKnob::WaterLight))]),
    (
        Group::People,
        &[
            Own(Field::Speed(SpeedKnob::People)),
            Own(Field::Speed(SpeedKnob::Cars)),
            Title("hair"),
            Title("motion_blur"),
            Title(knobs::SHARPENING),
            Title(knobs::SHARPENING_STRENGTH),
            Title(knobs::FSR_SHARPENING),
            Own(Field::Speed(SpeedKnob::FilmGrain)),
        ],
    ),
];

impl Page {
    /// The page `knob` is on.
    pub fn of(knob: &Knob) -> Page {
        let first = || GRAPHICS.iter().any(|(_, places)| places.contains(&Title(knob.key)));
        match knob.state {
            State::NoEffect(_) | State::Locked(_) | State::Elsewhere(..) | State::Unseen(_) => Page::Unsupported,
            State::Works if first() => Page::Graphics,
            State::Works => Page::Advanced,
        }
    }
}

/// The heading `field` stands under; `None`: a row above or without one.
pub fn group_of(field: Field) -> Option<Group> {
    match field {
        Field::Title(index) => KNOBS.get(index).map(|knob| knob.group),
        Field::Effect(_) => Some(Group::ScreenEffects),
        _ => GRAPHICS.iter().find(|(_, places)| places.contains(&Own(field))).map(|(group, _)| *group),
    }
}

/// The rows of `page` with their headings. Off the Graphics page a group keeps
/// the order of the table.
pub(crate) fn rows(page: Page) -> Vec<Row> {
    let mut rows = Vec::new();
    for group in Group::ALL {
        let from = rows.len();
        rows.push(Row::Heading(group));
        rows.extend(match page {
            Page::Graphics => graphics(group),
            Page::Advanced | Page::Unsupported => others(page, group),
        });
        // No heading over nothing.
        if rows.len() == from + 1 {
            rows.truncate(from);
        }
    }
    rows
}

fn graphics(group: Group) -> Vec<Row> {
    let places = GRAPHICS.iter().filter(|(of, _)| *of == group).flat_map(|(_, places)| *places);
    let field = |place: &Place| match *place {
        Title(key) => knobs::by_key(key).map(Field::Title),
        Own(field) => Some(field),
    };
    places.filter_map(field).map(Row::Set).collect()
}

fn others(page: Page, group: Group) -> Vec<Row> {
    let title = KNOBS.iter().enumerate().filter(|(_, knob)| knob.group == group && Page::of(knob) == page);
    let mut rows: Vec<_> = title.map(|(index, _)| Row::Set(Field::Title(index))).collect();
    if (page, group) == (Page::Advanced, Group::ScreenEffects) {
        rows.extend(Effect::ALL.map(|effect| Row::Set(Field::Effect(effect))));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key that no row has would leave its place empty without a word.
    #[test]
    fn every_place_of_the_graphics_page_is_a_row_that_works() {
        let mut seen = Vec::new();
        for (group, places) in GRAPHICS {
            for place in *places {
                assert!(!seen.contains(place), "{place:?} twice");
                seen.push(*place);
                if let Title(key) = place {
                    let knob = &KNOBS[knobs::by_key(key).unwrap_or_else(|| panic!("no row {key}"))];
                    assert_eq!((knob.group, Page::of(knob)), (*group, Page::Graphics), "{key}");
                }
            }
        }
        assert!((25..=36).contains(&seen.len()), "about thirty: {}", seen.len());
    }

    /// Every row is on one page once, and in the closed section only what changes
    /// nothing anyone saw or is set elsewhere.
    #[test]
    fn every_setting_of_the_title_is_on_one_page() {
        let pages = [Page::Graphics, Page::Advanced, Page::Unsupported].map(rows);
        for (index, knob) in KNOBS.iter().enumerate() {
            let times = pages.iter().flatten().filter(|row| **row == Row::Set(Field::Title(index))).count();
            assert_eq!(times, 1, "{}", knob.key);
            assert_eq!(Page::of(knob) == Page::Unsupported, knob.state != State::Works, "{}", knob.key);
        }
        for page in &pages {
            assert!(!page.is_empty() && !matches!(page.last(), Some(Row::Heading(_))));
        }
    }
}
