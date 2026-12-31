use super::*;
use crate::file;
use crate::first_start::{Found, Undecided};
use crate::hub;
use crate::knobs::by_key;
use crate::menu::{Row, Tab};
use crate::model::{Applies, Field, Settings};
use crate::profiles::{Profile, in_force};
use crate::tests::HUB_TESTS;

const GIB: u64 = 1 << 30;
const MIB: u64 = 1 << 20;

fn own(own: u64) -> Card {
    Card { own, shared: false }
}

fn on() -> Settings {
    Settings { low_video_memory: true, ..Settings::default() }
}

/// What a start with `card` makes of a file with `text`; `None`: there is no file.
fn started(text: Option<&str>, card: Card) -> Settings {
    let dir = std::env::temp_dir().join(format!("enginehook-low-memory-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(file::FILE_NAME);
    if let Some(text) = text {
        std::fs::write(&path, text).unwrap();
    }
    hub::forget_for_test();
    hub::init(path.clone());
    set_card(card);
    let found = hub::settings().asks_the_card().then_some(Found::Lite);
    hub::first_start(Some((1920, 1080)), found);
    assert!(!hub::first_start_due());
    // The answer is in the file: another card later changes nothing.
    let settings = file::load(&path).unwrap();
    assert_eq!(settings, hub::settings());
    hub::forget_for_test();
    hub::init(path);
    set_card(own(if settings.low_video_memory { 24 * GIB } else { 4 * GIB }));
    assert_eq!(hub::first_start(None, None), None, "decided once");
    assert_eq!(hub::settings(), settings);
    forget_card();
    hub::reset_for_test(Settings::default());
    let _ = std::fs::remove_dir_all(&dir);
    settings
}

#[test]
fn only_a_card_of_its_own_with_up_to_8_gb_starts_with_it() {
    for (card, want) in [
        (own(4 * GIB), true),
        (own(6 * GIB), true),
        // 8 GB cards tell a little less, or a little more.
        (own(8_176 * MIB), true),
        (own(8 * GIB), true),
        (own(9 * GIB), true),
        (own(9 * GIB + 1), false),
        (own(10 * GIB - 200 * MIB), false),
        (own(12 * GIB), false),
        (own(16 * GIB), false),
        (own(24 * GIB), false),
        // Not told.
        (own(0), false),
        // Built into the processor, whatever it calls its own.
        (Card { own: 512 * MIB, shared: true }, false),
        (Card { own: 8 * GIB, shared: true }, false),
    ] {
        assert_eq!(card.starts_on(), want, "{card:?}");
    }
}

#[test]
fn the_first_start_decides_once_also_for_a_file_of_an_earlier_version() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let old = "fps_cap = 75\ntitle.local_light_maps = high\n";
    for (card, want) in [(own(8 * GIB), true), (own(16 * GIB), false), (own(0), false), (Card { own: 2 * GIB, shared: true }, false)] {
        assert_eq!(started(None, card).low_video_memory, want, "{card:?}");
        let kept = started(Some(old), card);
        assert_eq!(kept.low_video_memory, want, "{card:?}");
        // All the rest is what the file said.
        assert_eq!(Settings { low_video_memory: false, undecided: Undecided::DEFAULT, ..kept }, file::parse(old).unwrap());
    }
}

#[test]
fn what_the_player_chose_stays_on_every_card() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    for (line, want) in [("low_video_memory = on\n", true), ("low_video_memory = off\n", false)] {
        for card in [own(8 * GIB), own(24 * GIB), own(0)] {
            assert_eq!(started(Some(line), card).low_video_memory, want, "{line} {card:?}");
        }
    }
    assert!(started(Some("low_video_memory = first_start\n"), own(8 * GIB)).low_video_memory);
    // Off is a choice too where the file had no line: it is written as one.
    let dir = std::env::temp_dir().join(format!("enginehook-low-memory-off-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(file::FILE_NAME);
    std::fs::write(&path, "fps_cap = 75\n").unwrap();
    let off = file::load(&path).unwrap().choices(Field::LowVideoMemory).swap_remove(0);
    file::save(&path, &off).unwrap();
    assert!(std::fs::read_to_string(&path).unwrap().contains("\nlow_video_memory = off\n"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Only a save of the player's puts another in its place.
#[test]
fn a_file_that_cannot_be_read_is_left_alone_and_the_card_still_counts() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let dir = std::env::temp_dir().join(format!("enginehook-low-memory-bad-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(file::FILE_NAME);
    std::fs::write(&path, [0xff, 0xfe, 0x80]).unwrap();
    hub::forget_for_test();
    assert!(hub::init(path.clone()).1.is_some());
    set_card(own(8 * GIB));
    assert!(hub::first_start(None, None).is_some_and(|(settings, _)| settings.low_video_memory));
    assert_eq!(std::fs::read(&path).unwrap(), [0xff, 0xfe, 0x80]);
    forget_card();
    hub::reset_for_test(Settings::default());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn off_asks_exactly_what_was_asked_before() {
    let mut settings = Settings { low_video_memory: false, ..Settings::default() };
    assert_eq!(settings.asked_levels(), [None; KNOB_COUNT]);
    for profile in Profile::OFFERED {
        settings.set_profile(profile);
        assert_eq!(settings.asked_levels(), settings.title);
    }
}

#[test]
fn on_asks_the_lower_level_only_where_the_player_chose_nothing() {
    assert_eq!(rows().count(), LOWERED.len(), "every key is a row");
    for index in 0..KNOB_COUNT {
        let lowered = LOWERED.iter().find(|(key, _)| KNOBS[index].key == *key).map(|(_, level)| *level);
        assert_eq!(on().asked(index), lowered);
        let Some(level) = lowered else { continue };
        let knob = &KNOBS[index];
        assert!(knob.state.adjustable(), "{}", knob.key);
        assert!(knob.kind.bits(level) < in_force(index, None), "{} is lower than the title's own", knob.key);
        for choice in 0..knob.kind.count() as u8 {
            let mut settings = on();
            settings.title[index] = Some(choice);
            assert_eq!(settings.asked(index), Some(choice), "{}", knob.key);
        }
    }
    // The player's own choices are not touched, and nothing counts as untested.
    assert_eq!((on().title, on().untested()), ([None; KNOB_COUNT], None));
}

/// The title starts with the lowered levels, not only once a request reaches it.
#[test]
fn the_titles_first_apply_gets_the_levels_too() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let at_start = |settings: Settings| {
        hub::reset_for_test(settings);
        hub::asked_stores().iter().map(|store| (store.offset, store.value, store.width)).collect::<Vec<_>>()
    };
    assert_eq!(at_start(Settings { low_video_memory: false, ..Settings::default() }), []);
    assert_eq!(at_start(on()), [(0x68, 0, 4), (0x6C, 0, 4)], "lamp shadows and mirrors at Low");
    hub::reset_for_test(Settings::default());
}

#[test]
fn a_change_in_the_menu_asks_the_title_at_once_and_gives_back() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let offsets = || {
        let request = hub::take_title_request().expect("a request");
        request.stores.iter().map(|store| (store.offset, store.value)).collect::<Vec<_>>()
    };
    let wanted = |of: &dyn Fn(usize) -> u32| rows().map(|index| (KNOBS[index].offset, of(index))).collect::<Vec<_>>();
    let sorted = |mut all: Vec<(_, u32)>| {
        all.sort_unstable();
        all
    };
    hub::reset_for_test(Settings { undecided: Undecided::NONE, ..Settings::default() });
    hub::note_title_own([2; KNOB_COUNT]);
    assert!(!hub::title_request_waiting(), "off asks nothing");
    assert!(hub::key(crate::input::vk::F10, false, false));
    hub::show_for_test(Field::LowVideoMemory);
    assert!(hub::key(crate::input::vk::RIGHT, false, false));
    assert!(hub::settings().low_video_memory);
    assert_eq!(sorted(offsets()), sorted(wanted(&|_| 0)));
    let mirrors = by_key("planar_reflections").unwrap();
    assert_eq!(hub::title_menu::value(mirrors), Some(0), "the title's own page shows it");
    assert!(hub::key(crate::input::vk::RIGHT, false, false));
    assert!(!hub::settings().low_video_memory);
    assert_eq!(sorted(offsets()), sorted(wanted(&|index| crate::profiles::shipped(index).unwrap())));
    hub::reset_for_test(Settings::default());
}

#[test]
fn its_row_stands_under_the_presets_and_goes_back_to_what_the_card_gives() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let rows = Tab::Graphics.rows(false);
    let at = |field| rows.iter().position(|row| *row == Row::Set(field)).unwrap();
    assert_eq!(at(Field::LowVideoMemory), at(Field::Preset) + 1);
    assert_eq!(Field::LowVideoMemory.applies(), Applies::TitleReset);
    for (card, want) in [(own(8 * GIB), true), (own(16 * GIB), false)] {
        set_card(card);
        for value in [false, true] {
            let mut settings = Settings { low_video_memory: value, undecided: Undecided::NONE, ..Settings::default() };
            assert_eq!(settings.changed(Field::LowVideoMemory), value != want);
            settings.reset(Field::LowVideoMemory);
            assert_eq!((settings.low_video_memory, settings.undecided), (want, Undecided::DEFAULT));
        }
    }
    forget_card();
}

#[test]
fn neither_a_preset_nor_a_console_touches_it_and_the_log_tells_what_it_asks() {
    let mut settings = on();
    settings.set_preset(Some(3));
    settings.set_profile(Profile::SeriesS);
    assert!(settings.low_video_memory);
    let told = file::summary(&Settings { undecided: Undecided::NONE, ..on() });
    assert!(told.contains("low_video_memory=on") && told.contains("title.planar_reflections=title(low)"), "{told}");
    assert!(file::summary(&Settings::default()).contains("title.planar_reflections=title(high)"));
}
