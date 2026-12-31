use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use enginehook_mods::held;
use windows_sys::Win32::UI::Input::KeyboardAndMouse as vk;

use super::super::app::App;
use super::super::pad::Press as Button;
use super::super::scene::{Family, Hot, Id, Input, Page, Scene, Shape, Way};
use super::super::ui::{Do, Ui, Wanted};
use super::*;

fn put(mods: &Path, rel: &str, text: &[u8]) {
    let path = rel.split('/').fold(mods.to_path_buf(), |p, part| p.join(part));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn app_of(data_dir: &Path) -> App {
    let mut app = App::for_test();
    app.config.as_mut().unwrap().data_dir = data_dir.to_path_buf();
    app
}

/// The page of `data_dir`, read here and now.
fn read(app: &mut App) {
    let dir = app.config.as_ref().unwrap().data_dir.clone();
    app.mods = Mods { seen: Some(look(&dir)), fresh: true, ..Mods::default() };
}

/// A data folder of a test, with its mods folder.
fn home() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let mods = data.join(enginehook_mods::DIR);
    (dir, data, mods)
}

fn ui_of(data_dir: &Path) -> Ui {
    let mut ui = Ui::new(app_of(data_dir));
    ui.guide = None;
    ui.show_page(Page::Mods, 0);
    read(&mut ui.app);
    ui
}

/// The folders a start of the game uses, in their order: the game's own reading.
fn used_by_the_game(mods: &Path) -> Vec<String> {
    let (scan, _) = crate::mods::read(mods, false);
    scan.active().map(|m| m.folder.clone()).collect()
}

fn says(scene: &Scene, wanted: &str) -> bool {
    scene.shapes.iter().any(|s| matches!(s, Shape::Text { text, .. } if text.contains(wanted)))
}

fn row(ui: &Ui, name: &str) -> usize {
    ui.app.mods.seen.as_ref().unwrap().rows.iter().position(|row| row.name == name).unwrap_or_else(|| panic!("{name} is not in the list"))
}

fn on(app: &App) -> Vec<Option<bool>> {
    app.mods.seen.as_ref().unwrap().rows.iter().map(|row| row.on).collect()
}

/// A folder with a mod of every kind; `many`: a list that scrolls.
fn all_kinds(mods: &Path) {
    let long = "a name that no list can show whole ".repeat(7);
    put(mods, "bright/mod.json", br#"{ "schema": "openrage-mod/1", "name": "Bright Nights", "version": "1.2.0", "author": "someone" }"#);
    put(mods, "bright/data/common/data/a.xml", b"<a/>");
    put(mods, "dark/mod.json", br#"{ "name": "Dark Nights", "author": "someone else" }"#);
    put(mods, "dark/data/common/data/a.xml", b"<b/>");
    put(mods, "broken/mod.json", b"{ oops");
    put(mods, "needs/mod.json", br#"{ "name": "Addon", "version": "0.1", "requires": ["base-pack"] }"#);
    put(mods, "needs/data/common/data/b.xml", b"<b/>");
    put(mods, "car/stream/car.zft", b"model");
    put(mods, "trainer/trainer.asi", b"code");
    put(mods, "parked.disabled/data/common/data/c.xml", b"<c/>");
    put(mods, "not a zip.zip", b"hello, this is not a zip");
    put(mods, "loose.exe", b"code");
    for i in 0..6 {
        put(mods, &format!("packed/data/common/data/{i}.xml"), b"RSC8....");
    }
    let manifest = format!(r#"{{ "name": "{long}", "version": "{}", "author": "{long}", "requires": ["{}"] }}"#, "9.".repeat(60), "x".repeat(240));
    put(mods, "long/mod.json", manifest.as_bytes());
    put(mods, "long/data/common/data/d.xml", b"<d/>");
    put(mods, "wide/mod.json", "{ \"name\": \"\u{591c}\u{306e}\u{8857}\u{306e}\u{660e}\u{304b}\u{308a}\", \"requires\": [\"W\"] }".as_bytes());
    put(mods, "wide/data/common/data/e.xml", b"<e/>");
}

/// The page in every state, for the tests of the layouts: name, state, how far
/// the list is scrolled, what the hands are on.
pub(in super::super) fn states() -> Vec<(String, App, i32, Hot)> {
    let mut out = Vec::new();
    let mut add = |name: &str, app: App, scroll: i32, focus: Option<Press>, input: Input| {
        out.push((name.to_owned(), app, scroll, Hot { focus: focus.map(Id::Mods), input, ..Hot::default() }));
    };
    add("mods, reading", App::for_test(), 0, None, Input::Mouse);
    let (_dir, data, mods) = home();
    let app = |running: bool| {
        let mut app = app_of(&data);
        read(&mut app);
        app.mods.seen.as_mut().unwrap().running = running;
        app
    };
    add("mods, none", app(false), 0, Some(Press::OpenFolder), Input::Pad(Family::Letters));
    put(&mods, "loose.exe", b"code");
    add("mods, off none but a program", app(true), 0, None, Input::Mouse);
    all_kinds(&mods);
    for scroll in [0, 260, 520, 780] {
        add(&format!("mods, list {scroll}"), app(false), scroll, Some(Press::Row(1)), Input::Pad(Family::Letters));
    }
    add("mods, off running", app(true), 0, None, Input::Mouse);
    let mut failed = app(false);
    failed.say(true, "Not saved: the disk is full".into());
    add("mods, off not saved", failed, 0, None, Input::Mouse);
    let mut switched = app(false);
    switched.mods.switch(0).unwrap();
    add("mods, off switched", switched, 0, None, Input::Mouse);
    put(&mods, "load_order.json", b"{ oops");
    add("mods, off list broken", app(false), 0, None, Input::Mouse);
    for (name, input) in [("Mouse", Input::Mouse), ("Keys", Input::Keys), ("Letters", Input::Pad(Family::Letters)), ("Shapes", Input::Pad(Family::Shapes))] {
        for press in [Press::OpenFolder, Press::Row(0), Press::Row(1)] {
            add(&format!("hints {name} {press:?} of mods"), app(false), 0, Some(press), input);
        }
    }
    // The mods with their own code: off, on, and each question.
    std::fs::remove_dir_all(&mods).unwrap();
    code::tests::put_code(&mods, true);
    let coded = |presses: &[Code]| {
        let mut app = app(false);
        for press in presses {
            app.press_mods(Press::Code(*press));
            app.mods.seen = Some(look(&data));
        }
        app
    };
    let trainer = Code::File(2);
    add("mods, code off", coded(&[]), 0, Some(Press::Code(Code::All)), Input::Keys);
    add("mods, code question", coded(&[Code::All]), 0, Some(Press::Code(Code::No)), Input::Keys);
    add("mods, code on", coded(&[Code::All, Code::Yes, trainer, Code::Yes]), 0, Some(Press::Code(trainer)), Input::Pad(Family::Letters));
    for at in [0, 2] {
        // The first question allowed is taken back: it is asked again.
        add(&format!("mods, code question {at}"), coded(&if at == 2 { vec![trainer, trainer] } else { vec![Code::File(at)] }), 0, Some(Press::Code(Code::No)), Input::Pad(Family::Shapes));
    }
    std::fs::write(mods.join("Trainer.asi"), crate::code_mods::tests::library(crate::code_mods::tests::Start::SaysNo, 0x1_8000_0000, None)).unwrap();
    add("mods, off code changed", coded(&[]), 0, None, Input::Mouse);
    std::fs::write(data.join(enginehook_host::layout::CODE_MODS), b"damaged").unwrap();
    add("mods, off code list damaged", coded(&[]), 0, None, Input::Mouse);
    std::fs::remove_dir_all(&mods).unwrap();
    all_kinds(&mods);
    held::starting(&mods, &["bright".into()]).unwrap();
    add("mods, held", app(false), 0, Some(Press::TurnOn), Input::Keys);
    out
}

#[test]
fn a_switch_reaches_the_games_own_reading_and_outlives_the_launcher() {
    let (_dir, data, mods) = home();
    put(&mods, "one/data/common/a.xml", b"1");
    put(&mods, "two/data/common/a.xml", b"2");
    let before = std::fs::read_dir(mods.join("one")).unwrap().count();
    assert_eq!(used_by_the_game(&mods), ["one", "two"]);
    let mut ui = ui_of(&data);
    let target = Id::Mods(Press::Switch(row(&ui, "two")));
    let area = ui.scene().find(target).unwrap().shown;
    ui.press(area.right() - 10, area.y + 12);
    assert_eq!(ui.release(area.right() - 10, area.y + 12), Do::Draw);
    assert_eq!(ui.app.notice, None);
    assert_eq!(on(&ui.app), [Some(true), Some(false)], "the switch shows at once");
    assert_eq!(used_by_the_game(&mods), ["one"]);
    // Another launcher, later; a mod added meanwhile is on, one removed is gone.
    put(&mods, "three/data/common/b.xml", b"3");
    let mut ui = ui_of(&data);
    assert_eq!(on(&ui.app), [Some(true), Some(true), Some(false)]);
    assert_eq!(used_by_the_game(&mods), ["one", "three"]);
    let two = row(&ui, "two");
    ui.app.press_mods(Press::Row(two));
    assert_eq!(used_by_the_game(&mods), ["one", "two", "three"], "it is back at its place");
    std::fs::remove_dir_all(mods.join("two")).unwrap();
    let ui = ui_of(&data);
    assert_eq!(on(&ui.app).len(), 2);
    assert_eq!(std::fs::read_dir(mods.join("one")).unwrap().count(), before, "nothing in a mod changed");
}

/// What the page says of a mod is what the game does with it.
#[test]
fn the_page_and_the_game_agree_on_every_mod() {
    let (_dir, data, mods) = home();
    all_kinds(&mods);
    let mut app = app_of(&data);
    read(&mut app);
    let seen = app.mods.seen.as_ref().unwrap();
    let (scan, _) = crate::mods::read(&mods, false);
    assert_eq!(seen.rows.len(), scan.mods.len());
    for (row, m) in seen.rows.iter().zip(&scan.mods) {
        assert_eq!(row.id, m.manifest.id);
        assert_eq!(row.standing == Standing::Used, m.status == Status::Active, "{}", m.folder);
        assert!(m.said.iter().take(MOST_REASONS - 1).all(|said| row.reasons.contains(&plain(&said.sentence()))), "{}: {:?}", m.folder, row.reasons);
    }
    let row = |name: &str| seen.rows.iter().find(|row| row.name == name).unwrap();
    assert!(row("Bright Nights").details.starts_with("Version 1.2.0, by someone"));
    assert!(row("Bright Nights").details.ends_with("In the mods folder: bright"));
    assert!(row("Bright Nights").reasons[0].contains("\"Dark Nights\""), "whose file it is");
    assert_eq!((row("broken").on, row("trainer").on, row("not a zip").on), (None, None, None));
    assert!(row("broken").reasons[0].contains("mod.json cannot be read (line 1"));
    assert!(row("Addon").reasons[0].contains("needs the mod \"base-pack\""));
    assert_eq!((row("parked").on, row("parked").state.as_str()), (Some(false), "Off"));
    // Its data files are looked at as at a start; what they are is said, not all six.
    assert_eq!(row("packed").state, "Not used");
    assert!(row("packed").reasons[0].contains("none of its files") && row("packed").reasons[1].contains("a packed resource") && row("packed").reasons.len() == MOST_REASONS);
    assert!(seen.notes.iter().any(|note| note.contains("loose.exe")));
}

#[test]
fn no_folder_says_what_to_do_and_reading_makes_none() {
    let (_dir, data, mods) = home();
    let mut ui = ui_of(&data);
    let scene = ui.scene();
    assert!(says(&scene, words::empty()) && says(&scene, words::empty_how()));
    assert!(!data.exists(), "a look writes nothing");
    ui.focus = Some(Id::Mods(Press::OpenFolder));
    assert_eq!(ui.key(vk::VK_RETURN, false), Some(Do::OpenFolder(Wanted::Mods)));
    assert_eq!(folder(&data).unwrap(), mods);
    assert!(mods.is_dir());
}

/// The window takes a dropped folder as the game's: not on this page.
#[test]
fn a_mod_dropped_on_the_page_does_not_become_the_games_folder() {
    let (_dir, data, _) = home();
    let mut ui = ui_of(&data);
    assert!(!ui.drop_is_the_game());
    assert!(says(&ui.scene(), words::dropped()));
    ui.show_page(Page::Play, 0);
    assert!(ui.drop_is_the_game());
}

#[test]
fn a_broken_list_is_said_and_kept_when_a_switch_writes_a_new_one() {
    let (_dir, data, mods) = home();
    put(&mods, "one/data/common/a.xml", b"1");
    put(&mods, "load_order.json", b"{ oops");
    let mut ui = ui_of(&data);
    assert!(says(&ui.scene(), "load_order.json cannot be read"));
    assert_eq!(used_by_the_game(&mods), ["one"], "the game does as the page says");
    ui.app.press_mods(Press::Switch(0));
    assert_eq!(ui.app.notice, None);
    assert!(used_by_the_game(&mods).is_empty());
    assert_eq!(std::fs::read(mods.join("load_order.json.old1")).unwrap(), b"{ oops");
}

#[test]
fn a_switch_that_cannot_be_saved_says_so_and_stays() {
    use std::os::windows::fs::OpenOptionsExt;
    let (_dir, data, mods) = home();
    put(&mods, "one/data/common/a.xml", b"1");
    let list = br#"{ "order": ["one"] }"#;
    put(&mods, "load_order.json", list);
    // Another program holds the list for itself: it can be neither read nor replaced.
    let holds = std::fs::OpenOptions::new().read(true).share_mode(0).open(mods.join("load_order.json")).unwrap();
    let mut ui = ui_of(&data);
    ui.app.press_mods(Press::Switch(0));
    assert_eq!(on(&ui.app), [Some(true)]);
    assert!(ui.app.notice.as_ref().is_some_and(|n| n.bad) && says(&ui.scene(), "Not saved"));
    drop(holds);
    assert_eq!(std::fs::read(mods.join("load_order.json")).unwrap(), list, "the player's list is whole");
}

#[test]
fn mods_held_off_after_a_stop_are_turned_on_again_here() {
    let (_dir, data, mods) = home();
    put(&mods, "one/data/common/a.xml", b"1");
    held::starting(&mods, &["one".into()]).unwrap();
    // The game that made the mark still runs: nothing is held, nothing touched.
    let running = crate::play::hold(&data).unwrap();
    let mut ui = ui_of(&data);
    assert!(says(&ui.scene(), words::foot_running()) && ui.scene().find(Id::Mods(Press::TurnOn)).is_none());
    drop(running);
    // It is gone and left its mark: the next start holds the mods off.
    read(&mut ui.app);
    let scene = ui.scene();
    assert!(says(&scene, words::held_title()) && says(&scene, "Off until you turn mods on again"));
    assert!(held::is_marked(&mods), "a look changes nothing");
    // The mod can be switched off before the others are turned on again.
    assert_eq!(on(&ui.app), [Some(true)]);
    ui.focus = Some(Id::Mods(Press::TurnOn));
    ui.key(vk::VK_RETURN, false);
    assert_eq!(ui.focus, Some(Id::Mods(Press::Row(0))));
    assert!(!held::settle(&mods).unwrap(), "the next start holds nothing");
    assert_eq!(used_by_the_game(&mods), ["one"]);
    read(&mut ui.app);
    assert!(ui.scene().find(Id::Mods(Press::TurnOn)).is_none());
}

#[test]
fn the_keyboard_and_a_pad_reach_every_mod_and_come_back() {
    let (_dir, data, mods) = home();
    all_kinds(&mods);
    let mut ui = ui_of(&data);
    let count = ui.app.mods.seen.as_ref().unwrap().rows.len();
    let press = |ui: &mut Ui, button| ui.pad(button, Family::Letters);
    ui.focus = Some(Id::Tab(Page::Mods));
    press(&mut ui, Button::Way(Way::Right));
    for row in 0..count {
        let focus = Id::Mods(Press::Row(row));
        assert_eq!(ui.focus, Some(focus));
        let scene = ui.scene();
        let (area, target) = (scene.list.unwrap().0, scene.find(focus).unwrap());
        assert!(target.area.y >= area.y && target.area.bottom() <= area.bottom(), "the list follows to {row}");
        press(&mut ui, Button::Way(Way::Down));
    }
    let all = Some(Id::Mods(Press::Code(Code::All)));
    assert_eq!(ui.focus, all, "after them those with their own code");
    press(&mut ui, Button::Way(Way::Down));
    assert_eq!(ui.focus, all, "the list has an end");
    // One that cannot be switched stays as it is.
    ui.focus = Some(Id::Mods(Press::Row(row(&ui, "broken"))));
    press(&mut ui, Button::Accept);
    assert!(!mods.join("load_order.json").exists());
    let bright = row(&ui, "Bright Nights");
    ui.focus = Some(Id::Mods(Press::Row(bright)));
    press(&mut ui, Button::Accept);
    assert_eq!(on(&ui.app)[bright], Some(false));
    ui.focus = Some(Id::Mods(Press::Row(0)));
    ui.wheel(-100_000);
    ui.key(vk::VK_UP, false);
    assert_eq!(ui.focus, Some(Id::Mods(Press::OpenFolder)));
    press(&mut ui, Button::Back);
    assert_eq!((ui.focus, ui.page), (Some(Id::Tab(Page::Mods)), Page::Mods));
    press(&mut ui, Button::Back);
    assert_eq!((ui.focus, ui.page), (Some(Id::Tab(Page::Play)), Page::Play));
}

#[test]
fn the_folder_is_read_on_another_thread_and_an_old_answer_is_not_shown() {
    let (_dir, data, mods) = home();
    put(&mods, "one/data/common/a.xml", b"1");
    let mut app = app_of(&data);
    let (send, news) = mpsc::channel();
    let read = |app: &mut App| {
        let send = send.clone();
        app.read_mods(move || send.send(std::thread::current().id()).unwrap());
    };
    let wait = || news.recv_timeout(Duration::from_secs(20)).expect("the reading ends");
    read(&mut app);
    read(&mut app);
    assert!(app.mods.reading() && app.mods.seen.is_none());
    assert_ne!(wait(), std::thread::current().id());
    app.mods.take();
    assert_eq!(on(&app), [Some(true)]);
    read(&mut app);
    assert!(!app.mods.reading(), "what is fresh is not read again");
    // A switch during a reading: the answer is from before it.
    app.mods.look_again();
    read(&mut app);
    wait();
    app.press_mods(Press::Switch(0));
    app.mods.take();
    assert_eq!(on(&app), [Some(false)]);
    read(&mut app);
    wait();
    app.mods.take();
    assert_eq!(on(&app), [Some(false)]);
    assert_eq!(app.mods.seen.as_ref().unwrap().rows[0].state, "Off");
    // Another data folder: the old list goes at once.
    app.config.as_mut().unwrap().data_dir = data.join("other");
    app.mods.look_again();
    read(&mut app);
    assert!(app.mods.seen.is_none());
    wait();
    app.mods.take();
    assert!(on(&app).is_empty());
}
