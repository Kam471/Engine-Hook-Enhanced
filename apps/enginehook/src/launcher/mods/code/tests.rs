use std::path::PathBuf;

use enginehook_host::layout::CODE_MODS;
use windows_sys::Win32::UI::Input::KeyboardAndMouse as vk;

use super::super::super::app::App;
use super::super::super::scene::{Family, Id, Page, Shape};
use super::super::super::pad::Press as Button;
use super::super::super::ui::Ui;
use super::super::{Mods, look};
use super::*;
use crate::code_mods::tests::{Start, library};

/// A data folder with two files of code; `long`: with names of any length.
pub(in super::super) fn put_code(mods: &std::path::Path, long: bool) {
    std::fs::create_dir_all(mods).unwrap();
    let code = library(Start::Fine, 0x1_8000_0000, None);
    std::fs::write(mods.join("Trainer.asi"), &code).unwrap();
    std::fs::write(mods.join("old 32-bit tool.dll"), b"MZ").unwrap();
    if long {
        std::fs::write(mods.join(format!("{}.asi", "a very long name ".repeat(8))), &code).unwrap();
    }
}

fn read(app: &mut App) {
    let dir = app.config.as_ref().unwrap().data_dir.clone();
    app.mods = Mods { seen: Some(look(&dir)), fresh: true, ..Mods::default() };
}

fn home() -> (tempfile::TempDir, PathBuf, Ui) {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    put_code(&data.join(enginehook_mods::DIR), false);
    let mut app = App::for_test();
    app.config.as_mut().unwrap().data_dir = data.clone();
    let mut ui = Ui::new(app);
    ui.guide = None;
    ui.show_page(Page::Mods, 0);
    read(&mut ui.app);
    (dir, data, ui)
}

fn at(ui: &Ui, name: &str) -> usize {
    ui.app.mods.seen.as_ref().unwrap().code.files.iter().position(|f| f.name == name).unwrap()
}

fn says(ui: &Ui, wanted: &str) -> bool {
    ui.scene().shapes.iter().any(|s| matches!(s, Shape::Text { text, .. } if text.contains(wanted)))
}

fn code(press: Code) -> Option<Id> {
    Some(Id::Mods(Press::Code(press)))
}

fn enter(ui: &mut Ui, at: Code) {
    ui.focus = code(at);
    ui.key(vk::VK_RETURN, false);
    if let Some(notice) = &ui.app.notice {
        assert!(!notice.bad, "{}", notice.text);
    }
}

/// Whether the next start would load `name`.
fn allowed(data: &std::path::Path, name: &str) -> bool {
    let consent = Consent::read(data).unwrap_or_default();
    let hash = file::hold(&data.join(enginehook_mods::DIR), name).unwrap().hash;
    consent.on && consent.allows(name, &hash)
}

#[test]
fn code_runs_only_after_the_switch_and_a_yes_for_the_file() {
    let (_dir, data, mut ui) = home();
    let trainer = at(&ui, "Trainer.asi");
    // Off: a file has no switch to use.
    enter(&mut ui, Code::File(trainer));
    assert!(ui.app.mods.question.is_none() && !data.join(CODE_MODS).exists());
    enter(&mut ui, Code::All);
    assert!(says(&ui, words::ask_all()) && says(&ui, words::danger()));
    assert_eq!(ui.focus, code(Code::No), "the default answer");
    // The other answer is one step away, for the keyboard and a pad.
    ui.key(vk::VK_LEFT, false);
    assert_eq!(ui.focus, code(Code::Yes));
    ui.key(vk::VK_RIGHT, false);
    assert_eq!(ui.focus, code(Code::No));
    assert!(!data.join(CODE_MODS).exists(), "a question allows nothing");
    // Pressing on and on never says yes.
    for _ in 0..6 {
        ui.key(vk::VK_RETURN, false);
    }
    assert!(!Consent::read(&data).unwrap().on);
    enter(&mut ui, Code::All);
    enter(&mut ui, Code::Yes);
    assert_eq!(ui.focus, code(Code::All));
    assert!(Consent::read(&data).unwrap().on && !allowed(&data, "Trainer.asi"));
    read(&mut ui.app);
    enter(&mut ui, Code::File(trainer));
    let hash = file::hold(&data.join(enginehook_mods::DIR), "Trainer.asi").unwrap().hash;
    assert!(says(&ui, "File: Trainer.asi") && says(&ui, &hash[..32]) && says(&ui, &hash[32..]) && says(&ui, words::not_signed()) && says(&ui, words::danger()));
    assert_eq!(ui.focus, code(Code::No));
    ui.key(vk::VK_RETURN, false);
    assert!(!allowed(&data, "Trainer.asi") && ui.focus == code(Code::File(trainer)));
    enter(&mut ui, Code::File(trainer));
    enter(&mut ui, Code::Yes);
    assert!(allowed(&data, "Trainer.asi") && says(&ui, words::code_allowed()));
    // Off again without a question.
    enter(&mut ui, Code::File(trainer));
    assert!(ui.app.mods.question.is_none() && !allowed(&data, "Trainer.asi"));
}

#[test]
fn back_another_page_and_a_yes_without_a_question_all_mean_no() {
    let (_dir, data, mut ui) = home();
    enter(&mut ui, Code::All);
    ui.key(vk::VK_ESCAPE, false);
    assert!(ui.app.mods.question.is_none() && ui.page == Page::Mods && ui.focus == code(Code::All));
    enter(&mut ui, Code::All);
    ui.pad(Button::Back, Family::Letters);
    assert!(ui.app.mods.question.is_none());
    enter(&mut ui, Code::All);
    ui.show_page(Page::Play, 0);
    ui.show_page(Page::Mods, 0);
    assert!(ui.app.mods.question.is_none());
    ui.app.press_mods(Press::Code(Code::Yes));
    assert_eq!(Consent::read(&data), Ok(Consent::default()));
}

#[test]
fn a_file_that_changes_is_asked_about_again_even_during_the_question() {
    let (_dir, data, mut ui) = home();
    let path = data.join(enginehook_mods::DIR).join("Trainer.asi");
    let trainer = at(&ui, "Trainer.asi");
    enter(&mut ui, Code::All);
    enter(&mut ui, Code::Yes);
    enter(&mut ui, Code::File(trainer));
    // Another file takes its place, and the page is read again, before the answer.
    std::fs::write(&path, library(Start::SaysNo, 0x1_8000_0000, None)).unwrap();
    let dir = ui.app.config.as_ref().unwrap().data_dir.clone();
    ui.app.mods.seen = Some(look(&dir));
    ui.app.press_mods(Press::Code(Code::Yes));
    assert!(!allowed(&data, "Trainer.asi"), "only what was shown is allowed");
    assert!(!ui.app.mods.seen.as_ref().unwrap().code.files[trainer].allowed);
    read(&mut ui.app);
    assert!(says(&ui, words::code_changed()));
}

#[test]
fn a_yes_that_cannot_be_saved_allows_nothing_and_says_so() {
    let (_dir, data, mut ui) = home();
    // A folder in the place of the list: it cannot be written.
    std::fs::create_dir(data.join(CODE_MODS)).unwrap();
    ui.app.press_mods(Press::Code(Code::All));
    ui.app.press_mods(Press::Code(Code::Yes));
    assert!(ui.app.notice.as_ref().is_some_and(|notice| notice.bad && notice.text.starts_with("Not saved: ")));
    assert!(!ui.app.mods.seen.as_ref().unwrap().code.on && Consent::read(&data).is_err());
}

#[test]
fn the_page_says_what_can_never_load_and_a_list_that_does_not_open() {
    let (_dir, data, mut ui) = home();
    let old = at(&ui, "old 32-bit tool.dll");
    assert!(says(&ui, "Never loaded: it is not a library for 64-bit Windows."));
    enter(&mut ui, Code::All);
    enter(&mut ui, Code::Yes);
    enter(&mut ui, Code::File(old));
    assert!(ui.app.mods.question.is_none());
    std::fs::write(data.join(CODE_MODS), b"came with a mod").unwrap();
    read(&mut ui.app);
    assert!(says(&ui, words::code_unreadable()) && !ui.app.mods.seen.as_ref().unwrap().code.on);
}
