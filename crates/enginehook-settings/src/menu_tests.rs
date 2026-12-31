//! The F10 menu: its rows, what keys, mouse and pad do, and its layout. The
//! widths of the letters are tested where the font is
//! (`enginehook-adapter::title_settings::menu_picture`).

use std::collections::HashSet;

use crate::achievements::{ALL as ACHIEVEMENTS, Standing, Standings};
use crate::first_start::NO_FSR4;
use crate::group::{Page, State};
use crate::hub;
use crate::input::{Key, Pad, PadKeys, vk};
use crate::knobs::{KNOB_COUNT, KNOBS};
use crate::menu::{Action, Effect, Limits, Menu, Row, Tab};
use crate::menu_view::{self, Area, HEIGHT, Hit, LIST_H, Look, MenuView, Placed, Scene, Shape, Tone, WIDTH};
use crate::model::{Applies, Field, FpsCap, PerfOverlay, Settings, Upscaler};
use crate::profiles::Profile;
use crate::tests::HUB_TESTS;

fn opened() -> (Menu, Settings) {
    let (mut menu, mut settings) = (Menu::default(), Settings::default());
    assert_eq!(menu.key(Key::Down, &mut settings), Effect::None, "closed: nothing");
    assert_eq!(menu.key(Key::Menu, &mut settings), Effect::Opened);
    (menu, settings)
}

fn scene_of(menu: &Menu, settings: &Settings, live: Option<&[u32]>) -> Scene {
    scene_on(menu, settings, live, false)
}

/// The same on a card without FSR 4 (`no_fsr4`) or with it.
fn scene_on(menu: &Menu, settings: &Settings, live: Option<&[u32]>, no_fsr4: bool) -> Scene {
    let mut scene = Scene::default();
    let kept = some_achievements();
    let mut menu = menu.clone();
    menu.limits.no_fsr4 |= no_fsr4;
    let view = MenuView { menu: &menu, settings, live, own: live, achievements: Some(&kept), status: None };
    menu_view::build(&view, &mut scene);
    scene
}

/// One unlocked, one hidden one found in a save, and one on its way.
fn some_achievements() -> Standings {
    let one = |percent, day: Option<&str>, found| Standing { percent, unlocked: day.map(str::to_owned), found };
    Standings::from([(17, one(100, Some("2026-12-30"), false)), (6, one(100, Some("2026-12-01"), true)), (13, one(40, None, false))])
}

fn texts(scene: &Scene) -> Vec<&str> {
    scene.shapes.iter().filter_map(|s| if let Shape::Text { text, .. } = s { Some(text.as_ref()) } else { None }).collect()
}

#[test]
fn every_setting_of_the_table_is_reached_by_key_and_shows() {
    let (mut menu, mut settings) = opened();
    let mut seen = HashSet::new();
    for tab in Tab::ALL {
        menu.show(tab);
        if tab == Tab::Advanced {
            // Its last button opens what the title does not support.
            menu.key(Key::Last, &mut settings);
            assert_eq!(menu.focused(), Some(Row::Button(Action::Unsupported)));
            menu.key(Key::Enter, &mut settings);
            menu.key(Key::First, &mut settings);
        }
        let first = menu.row;
        loop {
            let row = menu.focused().unwrap();
            if let Row::Set(Field::Title(index)) = row {
                assert!(seen.insert(index), "{} twice", KNOBS[index].key);
                assert_eq!(Tab::of(Field::Title(index)), tab);
            }
            let scene = scene_of(&menu, &settings, None);
            let place = scene.places.iter().find(|(_, hit)| *hit == Hit::Row(menu.row)).expect("the focused row shows").0;
            let whole = menu_view::top_of(&menu.rows, menu.row + 1) - menu_view::top_of(&menu.rows, menu.row);
            assert_eq!(place.h as i32, whole, "whole, not cut by the list's edge: {row:?}");
            menu.key(Key::Down, &mut settings);
            if menu.row == first {
                break;
            }
        }
    }
    assert_eq!(seen.len(), KNOB_COUNT);
    assert_eq!(settings, Settings::default(), "walking changes nothing");
}

#[test]
fn a_card_without_fsr4_is_not_offered_it_and_the_rows_say_why() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let press = |code| assert!(hub::key(code, false, false));
    let at = |upscaler| {
        hub::reset_for_test(Settings { upscaler, perf_overlay: PerfOverlay::Off, ..Settings::default() });
        press(vk::F10);
        hub::show_for_test(Field::Upscaler);
    };
    let now = || hub::settings().upscaler;
    let why = NO_FSR4.get();

    // A card that nothing was said about, or that has it: the row as it was.
    at(Upscaler::Rockstar);
    assert!(hub::offers_fsr4());
    press(vk::RIGHT);
    assert_eq!((now(), hub::status_for_test()), (Upscaler::Temporal, None));

    // Without it both ways round go past it; the others stay.
    at(Upscaler::Rockstar);
    hub::fsr4_unavailable();
    assert!(!hub::offers_fsr4());
    press(vk::RIGHT);
    assert_eq!(now(), Upscaler::Dlss);
    press(vk::LEFT);
    assert_eq!(now(), Upscaler::Rockstar);
    press(vk::LEFT);
    assert_eq!(now(), Upscaler::Native);
    press(vk::RIGHT);
    assert_eq!(now(), Upscaler::Rockstar);
    hub::reset_for_test(Settings { perf_overlay: PerfOverlay::Off, ..Settings::default() });

    // The focused row says it before anything is pressed, and the rows of FSR 4.
    let (mut menu, settings) = opened();
    for field in [Field::Upscaler, Field::Fsr4Model] {
        menu.show_field(field);
        assert!(texts(&scene_on(&menu, &settings, None, true)).contains(&why), "{field:?}");
        assert!(!texts(&scene_of(&menu, &settings, None)).contains(&why), "{field:?}");
    }
}

#[test]
fn the_first_opening_asks_once_and_no_other_key_does() {
    use std::sync::atomic::{AtomicU32, Ordering};
    static ASKED: AtomicU32 = AtomicU32::new(0);
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    hub::reset_for_test(Settings { perf_overlay: PerfOverlay::Off, ..Settings::default() });
    hub::at_first_opening(|| {
        ASKED.fetch_add(1, Ordering::Relaxed);
    });
    let after = |code| {
        hub::key(code, false, false);
        ASKED.load(Ordering::Relaxed)
    };
    assert_eq!([vk::F9, vk::RIGHT, vk::TAB].map(after), [0; 3], "the menu is closed");
    assert_eq!([vk::F10, vk::TAB, vk::F10, vk::F10, vk::F10].map(after), [1; 5]);
    hub::reset_for_test(Settings { perf_overlay: PerfOverlay::Off, ..Settings::default() });
}

#[test]
fn keys_step_values_tabs_and_groups() {
    let (mut menu, mut settings) = opened();
    assert_eq!(menu.field(), Some(Field::Profile), "the consoles first");
    menu.key(Key::NextGroup, &mut settings);
    assert!(matches!(menu.rows[menu.row - 1], Row::Heading(_)));
    let field = menu.field().unwrap();
    let Field::Title(index) = field else { panic!("{field:?}") };
    assert_eq!(menu.key(Key::Right, &mut settings), Effect::Changed(field));
    assert_eq!(settings.title[index], Some(0));
    let mut by_mouse = settings.clone();
    assert!(scene_of(&menu, &settings, None).places.iter().any(|(_, hit)| *hit == Hit::Reset(menu.row)), "marked as changed");
    assert_eq!(menu.press(Hit::Reset(menu.row), &mut by_mouse), Effect::Changed(field));
    assert_eq!(by_mouse, Settings::default());
    assert!(!scene_of(&menu, &by_mouse, None).places.iter().any(|(_, hit)| matches!(hit, Hit::Reset(_))));
    assert_eq!(menu.key(Key::Left, &mut settings), Effect::Changed(field));
    assert_eq!(settings.title[index], None);
    assert_eq!(menu.key(Key::Reset, &mut settings), Effect::None, "already the title's");
    menu.key(Key::PreviousGroup, &mut settings);
    assert_eq!(menu.field(), Some(Field::Profile), "past the line at the top");
    menu.key(Key::Up, &mut settings);
    assert_eq!(menu.row, menu.rows.len() - 1, "round to the last");
    menu.show(Tab::Display);
    assert_eq!(menu.key(Key::Enter, &mut settings), Effect::Changed(Field::FpsCap));
    assert_eq!(settings.fps_cap, FpsCap::whole(75), "Enter steps from the default 60");
    assert_eq!(menu.key(Key::Reset, &mut settings), Effect::Changed(Field::FpsCap));
    menu.key(Key::PreviousTab, &mut settings);
    assert_eq!(menu.tab, Tab::Advanced);
    assert_eq!(menu.key(Key::Escape, &mut settings), Effect::Closed { dirty: true });
    assert_eq!(menu.key(Key::Menu, &mut settings), Effect::Opened);
    assert_eq!(menu.key(Key::Menu, &mut settings), Effect::Closed { dirty: false });
    assert_eq!(Field::FpsCap.applies(), Applies::Now);
    assert_eq!(Field::AntiLag.applies(), Applies::NextLaunch);
    assert_eq!(Field::Internal.applies(), Applies::TitleReset);
    assert_eq!(Field::Present.applies(), Applies::Now);
}

#[test]
fn everything_goes_back_to_the_title_only_after_a_second_press() {
    let (mut menu, mut settings) = opened();
    settings.set_preset(Some(3));
    settings.fps_cap = FpsCap::whole(240);
    menu.row = menu.rows.iter().position(|r| *r == Row::Button(Action::GiveBack)).unwrap();
    assert_eq!(menu.key(Key::Enter, &mut settings), Effect::None);
    assert!(texts(&scene_of(&menu, &settings, None)).contains(&"Press again to do it"));
    menu.key(Key::Down, &mut settings);
    menu.key(Key::Up, &mut settings);
    assert_eq!(menu.key(Key::Enter, &mut settings), Effect::None, "another key takes the first press back");
    assert_eq!(menu.key(Key::Enter, &mut settings), Effect::Changed(Field::Profile));
    assert!(settings.title.iter().all(Option::is_none) && settings.fps_cap == FpsCap::whole(240));
}

/// Enter or the pad's button held down on what asks once more: only a new
/// press after letting go is the answer.
#[test]
fn a_button_held_down_does_not_answer_its_own_question() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let chosen = Settings { perf_overlay: PerfOverlay::Off, ..Settings::default() };
    hub::reset_for_test(chosen.clone());
    let shown = || hub::settings().show_hidden_achievements;
    let enter = |repeat| assert!(hub::key(vk::RETURN, false, repeat), "never the title's while the menu is open");
    hub::key(vk::F10, false, false);
    hub::key(vk::TAB, true, false);
    enter(false);
    for _ in 0..40 {
        enter(true);
    }
    assert!(!shown(), "held");
    enter(false);
    assert!(shown(), "pressed again");
    enter(true);
    assert!(shown(), "and not covered again by the same press");
    enter(false);
    assert!(!shown());

    let accept = Pad { accept: true, ..Pad::default() };
    assert!(hub::pad(Pad::default, 0));
    for now in 1..5_000 {
        hub::pad(|| accept, now);
    }
    assert!(!shown(), "held");
    hub::pad(Pad::default, 5_000);
    hub::pad(|| accept, 5_001);
    assert!(shown(), "pressed again");

    // The way to another setting: the same press does not change that one.
    let away = KNOBS.iter().position(|k| matches!(k.state, State::Elsewhere(..))).unwrap();
    hub::show_for_test(Field::Title(away));
    let before = hub::settings();
    enter(false);
    enter(true);
    assert_eq!(hub::settings(), before);
    hub::key(vk::F10, false, false);
    assert!(!hub::key(vk::RETURN, false, true), "closed: the title's");
    hub::reset_for_test(chosen);
}

/// No key, no button and no click changes what a row holds that says it is not
/// available, also where the mouse aims by an older picture.
#[test]
fn a_row_that_is_not_available_keeps_what_it_holds() {
    let trees = Field::Title(crate::knobs::by_key("trees").unwrap());
    let (mut menu, mut settings) = opened();
    // Away from the defaults, so that a reset would show too.
    settings.step(trees, true);
    settings.step(Field::FirstPersonFov, true);
    settings.step(Field::RenderScale, true);
    settings.step(Field::Fsr4Model, true);
    settings.upscaler = Upscaler::Rockstar;
    settings.first_person = false;
    let Field::Title(index) = trees else { unreachable!() };
    menu.limits.unavailable[index] = Some("not on this card");
    let kept = settings.clone();
    let rows = [trees, Field::FirstPersonFov, Field::RenderScale, Field::Fsr4Model];
    for (field, no_fsr4) in rows.into_iter().flat_map(|field| [(field, false), (field, true)]) {
        menu.limits.no_fsr4 = no_fsr4;
        menu.show_field(field);
        assert!(texts(&scene_of(&menu, &settings, None)).contains(&"Not available"), "{field:?}");
        for key in [Key::Left, Key::Right, Key::Enter, Key::Reset] {
            assert_eq!(menu.key(key, &mut settings), Effect::None, "{field:?} {key:?}");
        }
        let row = menu.row;
        for hit in [Hit::Row(row), Hit::Less(row), Hit::More(row), Hit::Reset(row), Hit::Choice(row, 0), Hit::Choice(row, 1)] {
            assert_eq!(menu.press(hit, &mut settings), Effect::None, "{field:?} {hit:?}");
        }
        assert_eq!(settings, kept, "{field:?}");
    }
    // Available again: the same keys change them.
    settings.upscaler = Upscaler::Temporal;
    settings.first_person = true;
    menu.limits = Limits::default();
    for field in rows {
        menu.show_field(field);
        assert_eq!(menu.key(Key::Right, &mut settings), Effect::Changed(field));
    }
}

#[test]
fn the_achievements_are_all_there_and_a_hidden_one_says_nothing_of_itself() {
    let (mut menu, mut settings) = opened();
    menu.show(Tab::Achievements);
    assert_eq!(menu.focused(), Some(Row::Button(Action::HiddenAchievements)));
    let covered = |menu: &mut Menu, settings: &Settings| {
        let mut hidden = 0;
        for (at, known) in ACHIEVEMENTS.iter().enumerate() {
            menu.show_row(at + 1);
            assert_eq!(menu.focused(), Some(Row::Achievement(at)));
            let scene = scene_of(menu, settings, None);
            let texts = texts(&scene);
            let covers = known.hidden && known.id != 6 && !settings.show_hidden_achievements;
            // The row and the card under the list.
            assert_eq!(texts.contains(&known.name.english()), !covers, "{}", known.id);
            assert_eq!(texts.contains(&known.about.english()), !covers, "{}", known.id);
            hidden += usize::from(covers);
        }
        hidden
    };
    assert!(texts(&scene_of(&menu, &settings, None)).contains(&"2 of 55 unlocked \u{B7} 65 of 1000 G"));
    assert_eq!(covered(&mut menu, &settings), 27);
    menu.show_row(1);
    for key in [Key::Left, Key::Right, Key::Enter, Key::Reset] {
        assert_eq!(menu.key(key, &mut settings), Effect::None, "nothing to set");
    }
    // Shown after a second press, and covered again at once.
    menu.show_row(0);
    assert_eq!(menu.key(Key::Enter, &mut settings), Effect::None);
    assert!(!settings.show_hidden_achievements);
    assert!(texts(&scene_of(&menu, &settings, None)).iter().any(|t| t.contains("parts of the story")), "it says what that shows");
    assert_eq!(menu.key(Key::Enter, &mut settings), Effect::Uncovered);
    assert!(settings.show_hidden_achievements);
    assert_eq!(covered(&mut menu, &settings), 0);
    menu.show_row(0);
    let scene = scene_of(&menu, &settings, None);
    let cover = texts(&scene).iter().filter(|t| **t == "Cover the hidden achievements").count();
    assert_eq!(cover, 2, "the button and the card say the same");
    assert!(!texts(&scene).iter().any(|t| t.starts_with("Show hidden") || t.starts_with("Also the names")));
    assert_eq!(menu.press(Hit::Row(0), &mut settings), Effect::Uncovered);
    assert!(!settings.show_hidden_achievements);
    assert_eq!(menu.key(Key::Escape, &mut settings), Effect::Closed { dirty: true }, "it is saved");
}

/// The words of the keys' line, a key and what it does in turn.
fn hints(menu: &Menu, settings: &Settings) -> Vec<String> {
    let line = HEIGHT - 17.0;
    let scene = scene_of(menu, settings, None);
    let of_line = scene.shapes.iter().filter_map(|s| match s {
        Shape::Text { y, text, .. } if *y == line && text != "Saved on closing" => Some(text.to_string()),
        _ => None,
    });
    of_line.collect()
}

/// The line names exactly the keys that do something on the focused row: each
/// is pressed on a copy of the menu.
#[test]
fn the_line_of_keys_names_those_that_act_on_the_focused_row() {
    let (mut menu, settings) = opened();
    let mut changed = settings.clone();
    changed.step(Field::Title(crate::knobs::by_key("trees").unwrap()), true);
    changed.fps_cap = FpsCap::whole(75);
    menu.unsupported = true;
    for (settings, tab) in [&settings, &changed].into_iter().flat_map(|s| Tab::ALL.map(|tab| (s, tab))) {
        menu.show(tab);
        for row in (0..menu.rows.len()).filter(|row| menu.rows[*row].stops()).collect::<Vec<_>>() {
            menu.show_row(row);
            // Whether a key changes a setting, and whether it does anything.
            let before = menu.clone();
            let acts = |key| {
                let (mut menu, mut after) = (before.clone(), settings.clone());
                let effect = menu.key(key, &mut after);
                let changes = after != *settings;
                (changes, changes || effect == Effect::WindowMode || menu.tab != tab || menu.row != row || menu.sure || !menu.unsupported)
            };
            let action = menu.on_action();
            let off = menu.field().is_some_and(|field| {
                let card = scene_of(&menu, settings, None);
                !action && !card.places.iter().any(|(_, hit)| matches!(hit, Hit::More(r) | Hit::Choice(r, _) if *r == row)) && !matches!(field, Field::Title(_))
            });
            for by_pad in [false, true] {
                menu.by_pad = by_pad;
                let line = hints(&menu, settings);
                let says = |word: &str| line.iter().any(|t| t == word);
                let what = format!("{:?} {by_pad} {line:?}", menu.focused());
                let changes = if by_pad { says("choose, change") } else { says("Left Right") && says("change") };
                // A row that is not available now has no arrows, and no hint of them.
                assert_eq!(changes, !off && acts(Key::Right).0, "{what}");
                assert_eq!(says("default"), !off && acts(Key::Reset).0, "{what}");
                assert_eq!(says("press"), action, "{what}");
                assert_eq!(says(if by_pad { "A, Cross" } else { "Enter" }), action, "{what}");
                assert!(!action || acts(Key::Enter).1, "{what}");
                assert_eq!(says("group") || says("next group"), tab.has_groups(), "{what}");
                assert!(says("close"), "{what}");
            }
        }
    }
}

/// Every action has the frame, and nothing that is no action.
#[test]
fn an_action_shows_that_it_can_be_pressed_and_how_it_stands() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    hub::reset_for_test(Settings { perf_overlay: PerfOverlay::Off, ..Settings::default() });
    hub::key(vk::F10, false, false);
    let mut scene = Scene::default();
    let mut look = || {
        let placed = hub::scene((1920, 1080), 1.0, &mut scene).unwrap();
        let grounds = scene.shapes.iter().filter_map(|s| if let Shape::Framed { ground, .. } = s { Some(*ground) } else { None });
        (grounds.collect::<Vec<_>>(), placed, scene.clone())
    };
    const CLOSE: Tone = Tone::Action(Look::Rest);
    hub::press(share(&look().2, look().1, Hit::Tab(Tab::Achievements)));
    hub::release();
    let (seen, placed, there) = look();
    assert_eq!(seen, [CLOSE, Tone::Action(Look::Focused)]);
    let button = share(&there, placed, Hit::Row(0));
    hub::pointer(button);
    assert_eq!(look().0, [CLOSE, Tone::Action(Look::Over)]);
    // Held down it asks once more, in the warning's colours; let go it stays so.
    hub::press(button);
    hub::release();
    assert_eq!(look().0, [CLOSE, Tone::WarnGround]);
    hub::press(button);
    assert_eq!(look().0, [CLOSE, Tone::Action(Look::Down)], "held");
    hub::release();
    assert_eq!(look().0, [CLOSE, Tone::Action(Look::Over)], "let go");
    hub::key(vk::DOWN, false, false);
    assert_eq!(look().0, [CLOSE, Tone::Action(Look::Rest)], "the focus is elsewhere");
    hub::key(vk::UP, false, false);
    assert!(hub::pad(Pad::default, 0));
    let accept = Pad { accept: true, ..Pad::default() };
    hub::pad(|| accept, 1);
    assert_eq!(look().0, [CLOSE, Tone::Action(Look::Down)], "held by the pad");
    hub::pad(Pad::default, 2);
    assert_eq!(look().0, [CLOSE, Tone::Action(Look::Focused)]);
    hub::key(vk::F10, false, false);
    hub::reset_for_test(Settings::default());
}

#[test]
fn the_achievements_are_read_only_while_their_page_shows() {
    use std::sync::atomic::{AtomicU32, Ordering};
    static READ: AtomicU32 = AtomicU32::new(0);
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    hub::reset_for_test(Settings::default());
    hub::achievements_from(|| {
        READ.fetch_add(1, Ordering::Relaxed);
        Some(some_achievements())
    });
    let mut scene = Scene::default();
    let mut draw = || {
        let _ = hub::scene((1920, 1080), 1.0, &mut scene);
        READ.load(Ordering::Relaxed)
    };
    assert_eq!(draw(), 0, "closed");
    hub::key(vk::F10, false, false);
    assert_eq!(draw(), 0, "another page");
    let before = hub::revision();
    hub::achievement_unlocked();
    assert_eq!(hub::revision(), before);
    hub::key(vk::TAB, true, false);
    let before = hub::revision();
    assert_eq!(draw(), 1);
    hub::achievement_unlocked();
    assert!(hub::revision() > before, "drawn again");
    hub::key(vk::F10, false, false);
    assert_eq!(draw(), 1);
    hub::reset_for_test(Settings::default());
}

#[test]
fn a_row_that_cannot_change_only_shows_and_one_decided_elsewhere_leads_there() {
    for (index, knob) in KNOBS.iter().enumerate() {
        let (mut menu, mut settings) = opened();
        menu.show_field(Field::Title(index));
        assert_eq!(menu.field(), Some(Field::Title(index)), "{}", knob.key);
        if knob.state.adjustable() {
            continue;
        }
        for key in [Key::Left, Key::Right, Key::Reset, Key::Enter] {
            assert_eq!(menu.key(key, &mut settings), Effect::None, "{}", knob.key);
        }
        assert_eq!(settings, Settings::default());
        if let State::Elsewhere(to, _) = knob.state {
            assert_eq!(menu.field(), Some(to), "{}", knob.key);
        } else {
            assert_eq!(Page::of(knob), Page::Unsupported);
            let scene = scene_of(&menu, &settings, None);
            assert!(!scene.places.iter().any(|(_, hit)| *hit == Hit::More(menu.row)), "no arrows");
        }
    }
}

#[test]
fn a_console_is_taken_whole_and_a_change_by_hand_is_custom() {
    let (mut menu, mut settings) = opened();
    let before = settings.clone();
    let profile = |s: &Settings| crate::layout::value_text(s, Field::Profile);
    assert_eq!(profile(&settings), "Xbox Series X", "what the title is here");
    let row = menu.row;
    assert_eq!(menu.press(Hit::Choice(row, 3), &mut settings), Effect::Changed(Field::Profile));
    assert_eq!(settings.profile(), Some(Profile::Ps5Pro));
    assert_eq!((settings.fps_cap, settings.internal, settings.upscaler), (before.fps_cap, before.internal, before.upscaler));
    assert_eq!(menu.key(Key::Left, &mut settings), Effect::Changed(Field::Profile));
    assert_eq!(settings.profile(), Some(Profile::Ps5));
    let (index, _) = Profile::Ps5.choices()[0];
    settings.step(Field::Title(index), true);
    assert_eq!(profile(&settings), "Custom");
    let scene = scene_of(&menu, &settings, None);
    assert!(texts(&scene).contains(&"Now: Custom") && texts(&scene).iter().all(|t| *t != "Custom"), "not one to pick");
    assert_eq!(menu.key(Key::Reset, &mut settings), Effect::Changed(Field::Profile));
    assert_eq!(settings, before);
}

#[test]
fn the_scrolled_list_stops_at_its_ends() {
    let (mut menu, _) = opened();
    menu.scroll_to(-500);
    assert_eq!(menu.scroll, 0);
    menu.scroll_to(1_000_000);
    let end = menu_view::top_of(&menu.rows, menu.rows.len());
    assert_eq!(menu.scroll, end - LIST_H, "the last row at the lower edge");
    assert_eq!(menu_view::scroll_at(&menu, 0.0).min(0), menu_view::scroll_at(&menu, 0.0), "above the bar is the start or before");
    menu.show(Tab::Game);
    assert_eq!((menu.scroll, menu_view::most_scroll(&menu.rows)), (0, 0));
    assert!(scene_of(&menu, &Settings::default(), None).places.iter().all(|(_, hit)| *hit != Hit::ScrollBar));
}

#[test]
fn what_is_drawn_and_pressed_stays_in_the_menu_and_apart() {
    let (mut menu, settings) = opened();
    for tab in Tab::ALL {
        menu.unsupported = true;
        menu.show(tab);
        for scroll in [0, 37, 1_000_000] {
            menu.scroll_to(scroll);
            let scene = scene_of(&menu, &settings, Some(&[1; KNOB_COUNT]));
            for (area, hit) in &scene.places {
                assert!(area.x >= 0.0 && area.y >= 0.0 && area.x + area.w <= WIDTH && area.y + area.h <= HEIGHT, "{hit:?}");
            }
            // A row holds its own controls; nothing else may overlap.
            let apart: Vec<_> = scene.places.iter().filter(|(_, hit)| !matches!(hit, Hit::Row(_) | Hit::Ground)).collect();
            for (i, (a, hit)) in apart.iter().enumerate() {
                for (b, other) in &apart[i + 1..] {
                    let meets = a.x + 0.01 < b.x + b.w && b.x + 0.01 < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
                    assert!(!meets, "{hit:?} and {other:?}");
                }
            }
        }
    }
}

#[test]
fn the_menu_fits_every_output_and_grows_with_it() {
    for (output, windows, size) in [
        ((1280, 720), 1.0, 1.0),
        ((1920, 1080), 1.0, 1.0),
        ((1920, 1080), 1.5, 1.2),
        ((2560, 1440), 1.0, 1.0),
        ((3840, 2160), 1.5, 1.2),
        ((5120, 1440), 1.0, 1.0),
        ((1024, 1280), 1.0, 1.0),
    ] {
        let p = Placed::new(output, windows, size);
        assert!(p.at.0 + p.size.0 as u32 <= output.0 && p.at.1 + p.size.1 as u32 <= output.1, "{output:?} {p:?}");
        let (x, y) = p.from_share((0.5, 0.5));
        assert!((x - WIDTH / 2.0).abs() < 1.0 && (y - HEIGHT / 2.0).abs() < 1.0, "the middle is the middle");
    }
    assert_eq!(Placed::new((1920, 1080), 1.0, 1.0).scale, 1.0);
    assert_eq!(Placed::new((3840, 2160), 1.5, 1.0).scale, 2.0);
}

#[test]
fn a_held_pad_presses_once_and_only_directions_repeat() {
    let mut keys = PadKeys::default();
    let down = Pad { down: true, ..Pad::default() };
    assert_eq!(keys.step(down, 0), Some(Key::Down));
    assert_eq!(keys.step(down, PadKeys::FIRST_MS - 1), None);
    assert_eq!(keys.step(down, PadKeys::FIRST_MS), Some(Key::Down));
    assert_eq!(keys.step(down, PadKeys::FIRST_MS + PadKeys::EVERY_MS), Some(Key::Down));
    let press = Pad { accept: true, ..Pad::default() };
    assert_eq!(keys.step(press, 1_000), Some(Key::Enter));
    assert_eq!(keys.step(press, 90_000), None);
    keys.mute(down);
    assert_eq!(keys.step(down, 100_000), None, "held as the menu opened");
    assert_eq!(keys.step(Pad::default(), 100_001), None);
    assert_eq!(keys.step(down, 100_002), Some(Key::Down));
}

/// The middle of `hit` as a share of the output.
fn share(scene: &Scene, placed: Placed, hit: Hit) -> (f32, f32) {
    let Area { x, y, w, h } = scene.places.iter().find(|(_, at)| *at == hit).unwrap_or_else(|| panic!("{hit:?}")).0;
    let to = |v: f32, at: u32, whole: u32| (at as f32 + v * placed.scale) / whole as f32;
    (to(x + w / 2.0, placed.at.0, placed.output.0), to(y + h / 2.0, placed.at.1, placed.output.1))
}

#[test]
fn mouse_and_pad_work_the_open_menu_and_nothing_while_it_is_closed() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    hub::reset_for_test(Settings { perf_overlay: PerfOverlay::Off, ..Settings::default() });
    let mut scene = Scene::default();
    assert_eq!((hub::opening(), hub::scene((2560, 1440), 1.0, &mut scene)), (0, None));
    assert!(!hub::pad(|| panic!("closed: the pads are not even looked at"), 0));
    hub::key(vk::F10, false, false);
    let opening = hub::opening();
    assert!(opening != 0 && hub::counter().0 == PerfOverlay::Off, "the menu is no work of the counter's");
    let placed = hub::scene((2560, 1440), 1.0, &mut scene).unwrap();

    let seen = hub::revision();
    let tab = share(&scene, placed, Hit::Tab(Tab::Display));
    hub::pointer(tab);
    let lit = hub::revision();
    assert_ne!(lit, seen, "a control under the mouse lights up");
    hub::pointer(tab);
    assert_eq!(hub::revision(), lit, "the same place draws nothing again");
    hub::press(tab);
    hub::release();
    let placed = hub::scene((2560, 1440), 1.0, &mut scene).unwrap();
    hub::press(share(&scene, placed, Hit::More(0)));
    assert_eq!(hub::settings().fps_cap, FpsCap::whole(75));

    // A long list by wheel and by its bar.
    hub::press(share(&scene, placed, Hit::Tab(Tab::Graphics)));
    let rows = |s: &Scene| s.places.iter().filter_map(|(_, h)| if let Hit::Row(r) = h { Some(*r) } else { None }).collect::<Vec<_>>();
    let placed = hub::scene((2560, 1440), 1.0, &mut scene).unwrap();
    let top = rows(&scene);
    hub::wheel(-2.0);
    hub::scene((2560, 1440), 1.0, &mut scene).unwrap();
    assert!(rows(&scene)[0] > top[0]);
    let bar = share(&scene, placed, Hit::ScrollBar);
    hub::press(bar);
    hub::pointer((bar.0, 1.0));
    hub::scene((2560, 1440), 1.0, &mut scene).unwrap();
    let last = Tab::Graphics.rows(false).len() - 1;
    assert_eq!(rows(&scene).last(), Some(&last), "the bar held down to the end");
    hub::release();

    let back = Pad { back: true, ..Pad::default() };
    assert!(hub::pad(|| back, 0), "held as the menu opened: no press");
    assert!(hub::pad(Pad::default, 1));
    assert!(hub::pad(|| back, 2), "the closing press is the menu's, not the title's");
    assert!(!hub::menu_open() && !hub::pad(Pad::default, 3));
    hub::key(vk::F10, false, false);
    assert_ne!(hub::opening(), opening, "an old picture is not this opening's");
    hub::key(vk::F10, false, false);
}

#[test]
fn a_live_value_that_stays_draws_nothing_again() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    hub::reset_for_test(Settings::default());
    hub::key(vk::F10, false, false);
    hub::show_for_test(Field::Title(crate::knobs::by_key("trees").unwrap()));
    hub::publish_title_levels([1; KNOB_COUNT]);
    let seen = hub::revision();
    hub::publish_title_levels([1; KNOB_COUNT]);
    assert_eq!(hub::revision(), seen);
    let mut scene = Scene::default();
    hub::scene((1920, 1080), 1.0, &mut scene).unwrap();
    assert!(texts(&scene).iter().any(|t| *t == "Default: Medium"), "{:?}", texts(&scene));
    hub::publish_title_levels([2; KNOB_COUNT]);
    assert_ne!(hub::revision(), seen);
    hub::key(vk::F10, false, false);
}

#[test]
fn the_games_own_graphics_tab_and_this_menu_show_one_value() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    hub::reset_for_test(Settings::default());
    let trees = crate::knobs::by_key("trees").unwrap();
    hub::key(vk::F10, false, false);
    hub::show_for_test(Field::Title(trees));
    let mut scene = Scene::default();
    hub::scene((1920, 1080), 1.0, &mut scene).unwrap();
    let seen = hub::revision();
    hub::title_menu::set(trees, Some(1));
    assert_ne!(hub::revision(), seen, "the open menu is drawn again");
    hub::scene((1920, 1080), 1.0, &mut scene).unwrap();
    assert!(texts(&scene).contains(&"Medium"));
    hub::key(vk::RIGHT, false, false);
    assert_eq!(hub::title_menu::value(trees), Some(2), "what the game's tab reads next");
    hub::key(vk::F10, false, false);
}
