use super::*;
use crate::effects::Effect;
use crate::group::State;
use crate::knobs::{self, KNOB_COUNT};
use crate::menu::{Row, Tab};
use crate::model::{Field, FpsCap, InternalResolution, Upscaler};
use crate::profiles::{RUNNING, shipped};

fn index(key: &str) -> usize {
    knobs::by_key(key).unwrap_or_else(|| panic!("no row {key}"))
}

/// The choice of row `key` that is stored as `bits`.
fn choice(key: &str, bits: u32) -> Option<u8> {
    Some(KNOBS[index(key)].kind.choice_of_bits(bits).unwrap())
}

#[test]
fn the_ports_own_settings_are_no_untested_graphics() {
    assert_eq!(Settings::default().untested(), None);
    assert_eq!(Settings::before_first_start().untested(), None);
    let mut own = Settings {
        internal: InternalResolution::P2160,
        upscaler: Upscaler::Temporal,
        render_scale: 50,
        fps_cap: FpsCap::Uncapped,
        ..Settings::default()
    };
    own.effects.set(Effect::ALL[0], !own.effects.on(Effect::ALL[0]));
    for field in [Field::Present, Field::TextureDetail, Field::Language, Field::PerfOverlay, Field::Subtitles] {
        own.step(field, true);
    }
    own.fixes = crate::fixes::Fixes::NONE;
    assert_eq!(own.untested(), None);
}

#[test]
fn a_preset_counts_by_what_it_changes_and_is_named() {
    let of = |profile| {
        let mut settings = Settings::default();
        settings.set_profile(profile);
        settings.untested()
    };
    assert_eq!(of(RUNNING), None);
    for profile in Profile::OFFERED.into_iter().filter(|profile| *profile != RUNNING) {
        let differs = profile.choices().into_iter().any(|(index, choice)| {
            choice.and_then(|choice| KNOBS[index].kind.bits(choice)).is_some_and(|bits| Some(bits) != profiles::in_force(index, None))
        });
        assert_eq!(of(profile).map(|untested| untested.preset), differs.then_some(Some(profile)), "{profile:?}");
    }
    assert!(of(Profile::Ps5Pro).is_some_and(|untested| untested.told().starts_with("preset=ps5-pro rows=")));
}

#[test]
fn only_the_presets_with_the_titles_own_values_are_tested() {
    let of = |field: Field| Settings::default().choices(field).into_iter().zip(tried(field)).collect::<Vec<_>>();
    let profiles = of(Field::Profile);
    assert_eq!(profiles.len(), Profile::OFFERED.len());
    for (choice, tried) in profiles {
        let wanted = match choice.profile().unwrap() {
            Profile::SeriesX => Tried::Tested,
            // Its values are those of the tested one.
            Profile::Ps5 => Tried::Alike,
            Profile::SeriesS | Profile::Ps5Pro | Profile::Ps5ProFeroz => Tried::Experimental,
        };
        assert_eq!(tried, wanted, "{:?}", choice.profile());
    }
    let presets = of(Field::Preset);
    assert!(presets.len() > 1);
    for (choice, tried) in presets {
        let wanted = if choice == Settings::default() { Tried::Tested } else { Tried::Experimental };
        assert_eq!(tried, wanted, "{:?}", choice.title);
    }
}

#[test]
fn the_menus_say_how_far_the_settings_are_from_the_tested_preset() {
    let mut settings = Settings::default();
    assert!(heading().contains(TESTED.label()));
    assert_eq!(settings.from_tested(), m::f10_experimental_now(0));
    let hair = index("hair");
    settings.title[hair] = KNOBS[hair].kind.choice_of_bits(shipped(hair).unwrap());
    assert!(settings.changed(Field::Title(hair)) && !settings.experimental(hair), "by hand to the same value");
    settings.set_profile(Profile::Ps5Pro);
    let marked = (0..KNOB_COUNT).filter(|index| settings.experimental(*index)).count();
    assert_eq!(settings.untested().map(|untested| untested.rows.len()), Some(marked));
    assert_eq!(settings.from_tested(), m::f10_experimental_now(marked));
}

/// The state of a row is one word of the table: where nothing was seen the row
/// stays usable, where nothing reads the value it does not.
#[test]
fn a_row_nobody_saw_a_difference_from_is_not_called_without_effect() {
    let unseen: Vec<_> = KNOBS.iter().filter(|knob| matches!(knob.state, State::Unseen(_))).collect();
    assert!(unseen.iter().all(|knob| knob.state.adjustable() && knob.state.why().is_some()));
    assert!(unseen.iter().any(|knob| knob.key == "particles"));
    assert!(matches!(KNOBS[index("surface_relief")].state, State::NoEffect(_)));
}

/// The mark is of the row, not of what it holds.
#[test]
fn every_setting_that_can_be_tried_carries_the_mark() {
    for (index, knob) in KNOBS.iter().enumerate() {
        assert_eq!(marked(Field::Title(index)), knob.state.adjustable(), "{}", knob.key);
    }
    for tab in [Tab::Graphics, Tab::Advanced] {
        for row in tab.rows(false) {
            let plain = matches!(row, Row::Set(Field::Profile | Field::Preset | Field::Effect(_)));
            assert!(!matches!(row, Row::Set(field) if marked(field) == plain), "{row:?}");
        }
    }
    let default = Settings::default();
    assert!((0..KNOB_COUNT).all(|index| !default.off_tested(Field::Title(index))));
}

/// What it changes and what it costs, in sentences.
#[test]
fn every_row_that_works_has_a_whole_help() {
    let settings = Settings::default();
    for row in [Tab::Graphics, Tab::Advanced].into_iter().flat_map(|tab| tab.rows(false)) {
        let Row::Set(field) = row else { continue };
        if matches!(field, Field::Speed(_)) {
            continue;
        }
        let help = crate::layout::help_text(&settings, field);
        let sentences = help.split(". ").count();
        let wanted = if matches!(field, Field::Profile | Field::Preset | Field::LowVideoMemory) { 1 } else { 2 };
        assert_eq!(sentences, wanted, "{help}");
        assert!(!help.contains("  ") && !help.contains(".."), "{help}");
    }
}

#[test]
fn a_row_counts_by_its_value_in_force() {
    let mut settings = Settings::default();
    // By hand to what the title ships: by its preset, by the row's own
    // default, by the note of the choice.
    let (hair, far, distance) = (index("hair"), index("rt_far_lights"), index("texture_distance"));
    settings.title[hair] = choice("hair", shipped(hair).unwrap());
    settings.title[far] = choice("rt_far_lights", KNOBS[far].own.unwrap());
    settings.title[distance] = choice("texture_distance", 1f32.to_bits());
    // A level that does what the shipped one does.
    let grass = index("grass_sun_occlusion");
    assert_eq!(shipped(grass), Some(1));
    settings.title[grass] = KNOBS[grass].kind.parse("high");
    assert_eq!(settings.untested(), None);
    // Another value, and a row whose default no table names.
    let (gi, decals) = (index("global_illumination"), index("decals"));
    settings.title[gi] = Some(3);
    settings.title[decals] = Some(0);
    let untested = settings.untested().unwrap();
    assert_eq!(untested, Untested { rows: vec![gi, decals], preset: None });
    assert_eq!(untested.told(), "preset=none rows=global_illumination decals");
    // Back: only those rows, and nothing of the port's.
    settings.internal = InternalResolution::P2160;
    let mut back = settings.clone();
    back.leave_untested();
    settings.title[gi] = None;
    settings.title[decals] = None;
    assert_eq!((back.untested(), &back), (None, &settings));
    // A row this version does nothing with.
    let idle = (0..KNOB_COUNT).find(|index| !KNOBS[*index].state.adjustable()).unwrap();
    back.title[idle] = Some(0);
    assert_eq!(back.untested(), None);
}
