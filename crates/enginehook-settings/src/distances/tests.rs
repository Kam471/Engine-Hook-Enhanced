use super::*;
use crate::file;
use crate::menu::Tab;
use crate::model::{Applies, Field, Settings};

fn every() -> impl Iterator<Item = Distances> {
    GrassDistance::ALL.into_iter().flat_map(|grass| WorldDistances::ALL.map(|world| Distances { grass, world }))
}

#[test]
fn the_titles_own_is_the_default_and_every_choice_survives_the_file() {
    assert_eq!(Settings::default().distances, Distances { grass: GrassDistance::Title, world: WorldDistances::Title });
    assert_eq!(Distances::default().code(), 0);
    for distances in every() {
        let settings = Settings { distances, ..Settings::default() };
        assert_eq!(file::parse(&file::render(&settings)).expect("round trip"), settings);
        assert_eq!(Distances::of_code(distances.code()), distances);
        let mut reset = settings.clone();
        reset.set_preset(Some(0));
        assert_eq!(reset.distances, distances, "no preset touches it");
        reset.reset_graphics();
        assert_eq!(reset, Settings::default());
    }
    assert!(file::parse("grass_distance = 0.5").is_err());
    assert!(file::parse("small_console_distances = between").is_err());
}

#[test]
fn both_rows_stand_on_the_graphics_page_and_change_in_the_game() {
    for field in [Field::GrassDistance, Field::WorldDistances] {
        assert_eq!((Tab::of(field), field.applies()), (Tab::Graphics, Applies::Now));
        let default = Settings::default();
        assert!(crate::untested::marked(field) && !default.off_tested(field), "marked at any value");
        let choices = default.choices(field);
        assert_eq!(choices.last(), Some(&default), "the highest is the title's own");
        for choice in &choices[..choices.len() - 1] {
            assert!(choice.changed(field) && choice.off_tested(field));
            assert_eq!(choice.untested(), None, "no setting of the title's");
            let mut back = choice.clone();
            back.reset(field);
            assert_eq!(back, default);
        }
        let mut stepped = default.clone();
        stepped.step(field, false);
        assert_eq!(stepped, choices[choices.len() - 2], "one step down");
    }
}
