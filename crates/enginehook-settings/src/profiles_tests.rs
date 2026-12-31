//! The real table: its shape, and what a choice of console does with it.

use super::*;
use crate::file::{self, FileError};
use crate::knobs::{self, CUSTOM_LEVEL, KNOB_COUNT, Kind, State};
use crate::model::{Applies, FpsCap, InternalResolution};

fn index(key: &str) -> usize {
    knobs::by_key(key).expect("a row")
}

#[test]
fn every_table_row_names_a_setting_once_with_values_of_its_kind() {
    let mut seen = [false; KNOB_COUNT];
    for (key, values) in table::ROWS {
        let at = index(key);
        assert!(!std::mem::replace(&mut seen[at], true), "{key}: twice");
        let knob = &KNOBS[at];
        assert!(values.iter().any(Option::is_some), "{key}: no console names it");
        for (profile, bits) in Profile::ALL.into_iter().zip(values) {
            assert_eq!(value(profile, at), *bits, "{key}");
            let Some(bits) = *bits else { continue };
            let fits = match knob.kind {
                Kind::Level | Kind::Levels(_) => bits <= CUSTOM_LEVEL,
                Kind::NotZero(_) => true,
                Kind::Switch => bits <= 1,
                // A row that cannot be set may have no choices to hold it.
                Kind::Choices(_) => !knob.state.adjustable() || knob.kind.choice_of_bits(bits).is_some(),
            };
            assert!(fits, "{profile:?} {key}: {bits}");
        }
    }
    assert_eq!(seen.iter().filter(|s| **s).count(), table::ROWS.len());
}

#[test]
fn the_four_consoles_are_complete() {
    // Every row is named by all four, but for these that only some name.
    let partial = [
        "water_tessellation",
        "motion_blur_strength",
        "rt_local",
        "rt_far_lights",
        "mip_bias",
        "ui_overlay",
    ];
    for (key, values) in table::ROWS {
        assert_eq!(values.iter().all(Option::is_some), !partial.contains(key), "{key}");
    }
}

#[test]
fn every_console_sets_every_row_it_can_and_nothing_else() {
    for profile in Profile::OFFERED {
        let before = Settings { fps_cap: FpsCap::whole(120), internal: InternalResolution::P2160, ..Settings::default() };
        let mut settings = before.clone();
        let left = settings.set_profile(profile);
        assert_eq!(settings.profile(), Some(profile));
        for (i, knob) in KNOBS.iter().enumerate() {
            // Soft shadows as the title ships them are no choice of the player's.
            let named = value(profile, i).filter(|bits| knob.key != crate::knobs::SOFT_SHADOWS || Some(*bits) != shipped(i));
            let set = settings.title[i].and_then(|c| knob.kind.bits(c));
            if knob.state.adjustable() && !left.contains(&i) {
                // Another number only where it does the same.
                let same = |bits: Option<u32>| bits.and_then(|bits| knob.kind.choice_of_bits(bits));
                assert_eq!(same(set), same(named), "{profile:?} {}", knob.key);
                assert!(set == named || matches!(knob.kind, Kind::Levels(_)), "{profile:?} {}", knob.key);
            } else {
                assert_eq!(set, None, "{profile:?} {}", knob.key);
            }
            assert!(!(left.contains(&i) && matches!(knob.state, State::Elsewhere(..))), "{}: ours, not a failure", knob.key);
        }
        assert!(left.contains(&index("water_lighting")), "named, and nothing reads it");
        let rest = Settings { title: before.title, console_profile: None, ..settings.clone() };
        assert_eq!(rest, before, "resolution, frame cap and the rest stay");
        // What reaches the title is what the rows hold, by the same two ways.
        let live = knobs::TitleRequest::of(&settings.title).stores.len();
        let start = knobs::start_stores(&settings.title, |_| None).len();
        let at_start_own = (KNOBS.iter().enumerate())
            .filter(|(i, k)| k.applies == Applies::NextLaunch && k.own.is_some() && settings.title[*i].is_none());
        assert_eq!(live + start, settings.title.iter().flatten().count() + at_start_own.count());
        assert_eq!(file::parse(&file::render(&settings)), Ok(settings));
    }
}

#[test]
fn two_consoles_with_the_same_values_keep_their_names() {
    let mut settings = Settings::default();
    for profile in [Profile::Ps5, Profile::SeriesX, Profile::Ps5] {
        settings.set_profile(profile);
        assert_eq!(settings.profile(), Some(profile));
    }
    settings.console_profile = None;
    assert_eq!(settings.profile(), Some(Profile::SeriesX), "the title's own console first");
}

#[test]
fn a_change_by_hand_is_custom_and_the_titles_own_is_series_x() {
    let mut settings = Settings::default();
    assert_eq!(settings.profile(), Some(RUNNING), "nothing chosen is what the title ships here");
    settings.set_profile(Profile::Ps5Pro);
    let hair = index("hair");
    settings.title[hair] = Some(0);
    assert_eq!(settings.profile(), None);
    settings.title[hair] = Some(2);
    assert_eq!(settings.profile(), Some(Profile::Ps5Pro), "back as it was");
    settings.title[index("rt_far_lights")] = None;
    assert_eq!(settings.profile(), None, "a row this console names and the title's own does not");
    settings.set_profile(Profile::SeriesS);
    assert_eq!(settings.title[index("rt_far_lights")], None, "a row the console does not name goes back");
    settings.fps_cap = FpsCap::Uncapped;
    assert_eq!(settings.profile(), Some(Profile::SeriesS), "the port's own settings are not part of it");
}

#[test]
fn a_member_the_title_saves_goes_back_to_what_it_ships() {
    let row = index("hd_vehicles");
    assert_eq!((KNOBS[row].applies, KNOBS[row].own), (Applies::NextLaunch, None));
    let stores = knobs::start_stores(&Settings::default().title, shipped);
    let asked = |key: &str| stores.iter().find(|s| s.offset == KNOBS[index(key)].offset).map(|s| s.value);
    assert_eq!(asked("hd_vehicles"), shipped(row));
    assert_eq!(asked(knobs::VARIABLE_RATE_SHADING), Some(0), "the row's own value first");
    assert_eq!(asked("hair_memory"), None, "the title never saves a level");
}

/// The title keeps every member but the levels in its own settings file: one
/// with no value to go back to would stay at an old choice for good.
#[test]
fn every_start_member_the_title_saves_has_a_value_to_go_back_to() {
    let stores = knobs::start_stores(&Settings::default().title, shipped);
    for knob in KNOBS.iter().filter(|k| k.applies == Applies::NextLaunch && k.state.adjustable() && !k.ours && !k.kind.is_level()) {
        assert!(stores.iter().any(|s| s.offset == knob.offset), "{}", knob.key);
    }
    let asked = |key: &str| stores.iter().find(|s| s.offset == KNOBS[index(key)].offset).map(|s| s.value);
    assert_eq!((asked("rt_moving_things"), asked("rt_far_lights")), (Some(1), Some(0)));
    assert_eq!((asked("mip_bias"), asked("lens_flare_size")), (Some(0), Some(2)));
}

#[test]
fn the_file_keeps_the_name_and_refuses_another() {
    let read = file::parse("console_profile = ps5-pro").expect("a console");
    assert_eq!(read.console_profile, Some(Profile::Ps5Pro));
    assert_eq!(file::parse("console_profile = none"), Ok(Settings::default()));
    assert!(matches!(file::parse("console_profile = ps4"), Err(FileError::BadValue { line: 1, .. })));
}

/// It is gone from the menus. Who had it starts with what the title ships here,
/// what was changed by hand since stays, and the next start finds the same.
#[test]
fn ferozs_ps5_pro_of_an_older_file_becomes_series_x() {
    assert!(!Profile::OFFERED.contains(&Profile::Ps5ProFeroz) && Profile::OFFERED.contains(&RUNNING));
    let mut settings = Settings { fps_cap: FpsCap::whole(120), ..Settings::default() };
    settings.set_profile(Profile::Ps5ProFeroz);
    let text = file::render(&settings);
    assert!(text.contains("console_profile = ps5-pro-feroz"));
    let now = file::parse(&text).unwrap();
    assert_eq!((now.untested(), now.profile(), now.console_profile, now.fps_cap), (None, Some(RUNNING), Some(RUNNING), settings.fps_cap));
    let decals = index("decals");
    settings.title[decals] = Some(0);
    assert_eq!(file::parse(&file::render(&settings)).unwrap().untested().map(|u| u.rows), Some(vec![decals]));
}

/// `text` as a version before the row for steady shadows wrote it.
fn older(settings: &Settings) -> String {
    let key = crate::speed::SpeedKnob::SteadySun.key();
    file::render(settings).lines().filter(|line| !line.contains(key)).map(|line| format!("{line}\n")).collect()
}

/// Its rays of the sun do not read the leaves' texture: trees threw squares.
#[test]
fn the_ps5_pro_leaves_the_suns_shadows_to_the_map_in_older_files_too() {
    let [sun, cascades] = ["rt_sun", "sun_cascades"].map(index);
    let mut settings = Settings::default();
    settings.set_profile(Profile::Ps5Pro);
    assert_eq!((settings.title[sun], settings.title[cascades]), (None, Some(2)));
    let new = settings.clone();
    (settings.title[sun], settings.title[cascades]) = (Some(2), Some(0));
    assert_eq!(file::parse(&older(&settings)), Ok(new), "as update 3 wrote it");
    // Chosen by hand it stays.
    (settings.title[sun], settings.title[cascades]) = (Some(2), Some(2));
    assert_eq!(file::parse(&file::render(&settings)), Ok(settings.clone()));
}

/// The lamps' shadows the same way, also from a file with both pairs as written before.
#[test]
fn the_ps5_pro_leaves_the_lamps_shadows_to_the_map_in_older_files_too() {
    let [lamps, maps, sun, cascades] = ["rt_local", "local_light_maps", "rt_sun", "sun_cascades"].map(index);
    let mut settings = Settings::default();
    settings.set_profile(Profile::Ps5Pro);
    assert_eq!((settings.title[lamps], settings.title[maps]), (None, Some(2)));
    let new = settings.clone();
    (settings.title[lamps], settings.title[maps]) = (Some(2), Some(0));
    assert_eq!(file::parse(&older(&settings)), Ok(new.clone()), "as update 3.2 wrote it");
    (settings.title[sun], settings.title[cascades]) = (Some(2), Some(0));
    assert_eq!(file::parse(&older(&settings)), Ok(new), "as update 3 wrote it");
    // Chosen by hand it stays.
    let mut own = Settings::default();
    own.set_profile(Profile::Ps5Pro);
    own.title[lamps] = Some(2);
    assert_eq!(file::parse(&file::render(&own)), Ok(own.clone()));
}

/// The console's real values, set by hand with its preset: each start used to put
/// them back to the preset's (reported on 31 December).
#[test]
fn ray_traced_shadows_chosen_by_hand_stay_over_every_start() {
    let rows = [("rt_sun", 2), ("sun_cascades", 0), ("rt_local", 2), ("local_light_maps", 0)].map(|(key, choice)| (index(key), choice));
    let mut settings = Settings::default();
    settings.set_profile(Profile::Ps5Pro);
    for (row, choice) in rows {
        settings.title[row] = Some(choice);
    }
    let dir = std::env::temp_dir().join(format!("enginehook-by-hand-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.ini");
    file::save(&path, &settings).unwrap();
    for _ in 0..3 {
        file::bring_up_to_date(&path).unwrap();
        assert_eq!(file::load(&path).unwrap().title, settings.title);
    }
    // A file of an older version is read anew once and written so: a choice after that stays.
    std::fs::write(&path, older(&settings)).unwrap();
    let read = file::load(&path).unwrap();
    assert_eq!(rows.map(|(row, _)| read.title[row]), [None, Some(2), None, Some(2)]);
    file::bring_up_to_date(&path).unwrap();
    assert_eq!(file::load(&path).unwrap(), read, "the old values are gone from the file");
    file::save(&path, &settings).unwrap();
    file::bring_up_to_date(&path).unwrap();
    assert_eq!(file::load(&path).unwrap().title, settings.title);
    std::fs::remove_dir_all(&dir).unwrap();
}
