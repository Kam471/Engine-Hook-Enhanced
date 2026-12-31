use super::super::app::Look;
use super::super::disk::Room;
use super::super::game_folder::State;
use super::super::pad::Press;
use super::super::pc::Pc;
use super::super::scene::{Family, Hot, Page, Way};
use super::super::session::{Kind, Session};
use super::super::ui::{Do, Ui};
use super::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_ESCAPE, VK_RETURN};

fn pc() -> Option<Pc> {
    Some(Pc { card: Some("AMD Radeon RX 7900 XTX".into()), refused: None, card_memory: Some(8 << 30), memory: Some(32 << 30), commit: Some(64 << 30), avx2: true })
}

fn look(ui: &mut Ui, game: State, converted: bool) {
    ui.app.looked(Look { game, room: Room { streams: false, converted, stored: 0, free: Some(300 << 30) }, hashed: None, shaders: Err("not looked".into()), pc: pc() });
    ui.settle();
}

/// An app with a folder of its own: what it chooses is written there.
fn own() -> (tempfile::TempDir, App) {
    let dir = tempfile::tempdir().unwrap();
    let program = dir.path().to_path_buf();
    let app = App::of(Ok(enginehook_host::Config {
        data_dir: program.join("data"),
        game_data_dir: program.join("data"),
        file: program.join(enginehook_host::layout::CONFIG),
        program_dir: program,
        ..enginehook_host::Config::default()
    }));
    (dir, app)
}

fn press(ui: &mut Ui, id: Id) -> Do {
    assert!(ui.scene().find(id).is_some_and(|t| t.enabled), "{id:?} cannot be pressed");
    ui.focus = Some(id);
    ui.key(VK_RETURN, false).unwrap()
}

#[test]
fn only_a_player_without_settings_is_led() {
    let app = App::for_test();
    assert!(wanted(&app), "no settings file yet");
    assert_eq!(Ui::new(app).guide, Some(Step::Folder));
    let mut app = App::for_test();
    app.first = false;
    assert!(!wanted(&app));
    let ui = Ui::new(app);
    assert!(ui.guide.is_none() && ui.scene().find(Id::Play).is_some(), "the Play page at once");
    let broken = App::of(Err(anyhow::anyhow!("parsing enginehook.toml")));
    assert!(!wanted(&broken), "the Play page says what is wrong with the file");
}

#[test]
fn the_steps_come_in_turn_and_each_waits_for_what_it_needs() {
    let (_dir, app) = own();
    let mut ui = Ui::new(app);
    look(&mut ui, State::NotChosen, false);
    assert_eq!(ui.guide, Some(Step::Folder));
    let scene = ui.scene();
    assert!(!scene.find(Id::Next).unwrap().enabled, "no folder, no next step");
    assert!(scene.find(Id::Pick(Folder::Game)).is_some() && scene.find(Id::GamePath).is_some());
    assert!(scene.find(Id::Back).is_none(), "nothing before the first step");
    assert!(scene.targets.iter().all(|t| !matches!(t.id, Id::Group(_) | Id::Tab(_) | Id::Find | Id::Play)), "nothing but the step");
    // A pad's first press lands on what can be done here.
    ui.pad(Press::Way(Way::Down), Family::Letters);
    assert_eq!(ui.focus, Some(Id::Pick(Folder::Game)));
    // The player chose the folder: the step says so and waits for the press.
    look(&mut ui, State::Found("1.0"), false);
    assert_eq!(ui.guide, Some(Step::Folder), "what was found is shown before it goes on");
    assert_eq!(press(&mut ui, Id::Next), Do::Draw);
    assert_eq!((ui.guide, ui.focus), (Some(Step::Pc), Some(Id::Next)));
    assert!(ui.scene().find(Id::Back).is_some());
    press(&mut ui, Id::Next);
    assert_eq!((ui.guide, ui.focus), (Some(Step::Files), Some(Id::FullCopy)), "a choice first");
    press(&mut ui, Id::SaveSpace);
    press(&mut ui, Id::Next);
    assert_eq!(ui.guide, Some(Step::Prepare));
    assert_eq!(press(&mut ui, Id::Next), Do::Start(Kind::Prepare));
    // While it prepares only the preparation's own buttons are there.
    ui.app.preparing = Some(Session::pretend(None, None));
    assert_eq!(ui.scene().targets.iter().map(|t| t.id).collect::<Vec<_>>(), [Id::Why, Id::Stop]);
    // It was stopped: the step is there again.
    ui.app.preparing = None;
    ui.settle();
    assert_eq!(ui.guide, Some(Step::Prepare));
    // It ended: nothing is left to lead to.
    look(&mut ui, State::Found("1.0"), true);
    assert_eq!((ui.guide, ui.page, ui.focus), (None, Page::Play, Some(Id::Play)));
    assert!(ui.scene().find(Id::Play).unwrap().enabled);
}

#[test]
fn back_goes_a_step_at_a_time_and_one_press_leaves_the_guide() {
    let (_dir, app) = own();
    let mut ui = Ui::new(app);
    look(&mut ui, State::NotChosen, false);
    look(&mut ui, State::Found("1.0"), false);
    press(&mut ui, Id::Next);
    press(&mut ui, Id::Next);
    press(&mut ui, Id::SaveSpace);
    press(&mut ui, Id::Next);
    assert_eq!(press(&mut ui, Id::Back), Do::Draw);
    assert_eq!(ui.guide, Some(Step::Files));
    assert_eq!(press(&mut ui, Id::Back), Do::Draw);
    assert_eq!(ui.guide, Some(Step::Pc));
    assert_eq!(ui.key(VK_ESCAPE, false), Some(Do::Draw));
    assert_eq!(ui.guide, Some(Step::Folder));
    assert_eq!(ui.pad(Press::Back, Family::Shapes), Do::Draw);
    assert_eq!(ui.guide, Some(Step::Folder), "a pad never closes the window");
    for other in [Press::Next, Press::Previous, Press::Menu] {
        ui.pad(other, Family::Shapes);
        assert_eq!((ui.guide, ui.page), (Some(Step::Folder), Page::Play), "{other:?} leads nowhere else");
    }
    assert_eq!(ui.key(VK_ESCAPE, false), Some(Do::Close), "Esc at the first step closes, as on the Play page");
    press(&mut ui, Id::SkipGuide);
    assert!(ui.guide.is_none() && ui.page == Page::Settings && ui.scene().find(Id::Group(0)).is_some(), "the settings, and the whole launcher");
    look(&mut ui, State::Found("1.0"), false);
    assert!(ui.guide.is_none(), "it does not come back");
}

/// The full copy is recommended, but the player chooses: nothing is picked, and
/// it goes on only then. Never a full copy where the drive has no room for it.
#[test]
fn how_the_files_are_kept_is_asked_before_anything_is_prepared() {
    let key = super::super::pads::TEXTURES.key;
    let room = |free: Option<u64>| Some(Room { streams: true, converted: false, stored: 0, free });
    let at_files = |free: Option<u64>| {
        let (dir, app) = own();
        let mut ui = Ui::new(app);
        look(&mut ui, State::Found("1.0"), false);
        ui.app.room = room(free);
        ui.guide = Some(Step::Files);
        (dir, ui)
    };
    for (id, full, written) in [(Id::FullCopy, true, "all"), (Id::SaveSpace, false, "8")] {
        let (_dir, mut ui) = at_files(Some(300 << 30));
        assert!(ui.app.kept().is_none() && !ui.scene().find(Id::Next).unwrap().enabled, "nothing is picked for the player");
        press(&mut ui, id);
        // (The room is looked at once more after a choice: that is this PC's own.)
        ui.app.room = room(Some(300 << 30));
        assert_eq!((ui.app.pads.get(key).as_deref(), ui.app.kept(), ui.guide), (Some(written), Some(full), Some(Step::Files)));
        press(&mut ui, Id::Next);
        assert_eq!((ui.app.pads.get(key).as_deref(), ui.guide), (Some(written), Some(Step::Prepare)));
    }
    // No room for the full copy: only the other can be chosen.
    let (_dir, mut ui) = at_files(Some(50 << 30));
    let scene = ui.scene();
    assert!(!scene.find(Id::FullCopy).unwrap().enabled && scene.find(Id::SaveSpace).unwrap().enabled);
    assert!(scene.find(Id::Pick(Folder::GameData)).is_some(), "another drive may have it");
    press(&mut ui, Id::SaveSpace);
    press(&mut ui, Id::Next);
    assert_eq!((ui.app.pads.get(key).as_deref(), ui.guide), (Some("8"), Some(Step::Prepare)));
}

#[test]
fn a_game_beside_the_program_has_the_first_step_done() {
    let mut ui = Ui::new(App::for_test());
    assert_eq!(ui.app.game, State::Checking);
    ui.settle();
    assert_eq!(ui.guide, Some(Step::Folder), "nothing is known yet");
    look(&mut ui, State::Found("1.0"), false);
    assert_eq!(ui.guide, Some(Step::Pc));
    // All of it done already (the settings were deleted): nobody is led.
    let mut ui = Ui::new(App::for_test());
    look(&mut ui, State::Found("1.0"), true);
    assert!(ui.guide.is_none());
}

fn facts_of(card: Option<&str>, avx2: bool, free: Option<u64>, converted: bool) -> Vec<Fact> {
    facts_with(Pc { card: card.map(str::to_owned), refused: None, card_memory: Some(8 << 30), memory: Some(16 << 30), commit: Some(40 << 30), avx2 }, free, converted)
}

fn facts_with(pc: Pc, free: Option<u64>, converted: bool) -> Vec<Fact> {
    let mut app = App::for_test();
    app.looked(Look { game: State::Found("1"), room: Room { streams: false, converted, stored: 0, free }, hashed: None, shaders: Err("not looked".into()), pc: Some(pc) });
    facts(&app)
}

#[test]
fn what_the_pc_has_is_said_with_what_to_do_about_it() {
    let by = |facts: &[Fact], name: &str| facts.iter().position(|f| f.name == name).unwrap();
    let own = "NVIDIA GeForce RTX 4080";
    let good = facts_of(Some(own), true, Some(300 << 30), false);
    assert!(good.iter().all(|f| f.advice.is_none() && f.button.is_none() && f.verdict != Verdict::Bad && f.verdict != Verdict::Warning));
    assert_eq!(good[by(&good, words::pc_memory())].found, words::gigabytes(16));
    assert_eq!(good[by(&good, words::pc_card_features())].verdict, Verdict::Open, "only the game's start can tell");
    // An old processor cannot run the program at all.
    let old = facts_of(Some(own), false, Some(300 << 30), false);
    let processor = &old[by(&old, words::pc_processor())];
    assert_eq!((processor.verdict, processor.advice.as_deref()), (Verdict::Bad, Some(words::pc_processor_old())));
    // Too little room: how much is missing, and the way to another drive.
    let short = facts_of(Some(own), true, Some(3 << 30), false);
    let space = &short[by(&short, words::pc_space())];
    assert_eq!(space.verdict, Verdict::Warning);
    assert!(space.advice.is_some() && space.button.map(|b| b.0) == Some(Id::Pick(Folder::GameData)));
    // Converted already: the space is no question.
    let done = facts_of(None, true, Some(0), true);
    assert_eq!(done[by(&done, words::pc_space())].verdict, Verdict::Good);
    assert_eq!(done[by(&done, words::pc_card())].found, words::pc_card_unknown());
    // Before the look: no verdict yet.
    let before = facts(&App::for_test());
    assert!(before.iter().all(|f| f.verdict == Verdict::Open && f.advice.is_none()), "nothing is said before it is known");
}

/// A small page file is said, after what stops the preparation, and stops nothing.
#[test]
fn a_small_page_file_is_warned_about() {
    let memory = |commit: Option<u64>| {
        let mut app = App::for_test();
        app.pc = Some(Pc { avx2: true, memory: Some(16 << 30), commit, ..Pc::default() });
        let facts = facts(&app);
        let fact = facts.iter().find(|f| f.name == words::pc_memory()).unwrap();
        (fact.verdict, fact.advice.clone())
    };
    assert_eq!(memory(Some(18 << 30)), (Verdict::Warning, Some(words::pc_memory_short(18, 36))));
    assert_eq!(memory(Some(36 << 30)), (Verdict::Plain, None));
    assert_eq!(memory(None), (Verdict::Plain, None), "nothing is claimed that Windows did not say");
    assert!(goes_on(Step::Pc, &App::for_test()));
}

/// The game's own answer, never the card's name, says whether it runs there.
#[test]
fn a_card_the_program_refuses_is_said_with_the_reason() {
    use enginehook_d3d12::device::{INTEL_NOT_SUPPORTED, NOT_SUPPORTED};
    for (stop, says) in [(INTEL_NOT_SUPPORTED, "Intel"), (NOT_SUPPORTED, "AMD or NVIDIA"), ("ags-initialize-failed", "AMD driver"), ("ags-library-export", "ags-library-export")] {
        let pc = Pc { card: Some("Some card".into()), refused: Some(stop), card_memory: None, memory: Some(16 << 30), commit: Some(40 << 30), avx2: true };
        let facts = facts_with(pc, Some(300 << 30), false);
        assert_eq!((facts[0].verdict, facts[0].found.as_str()), (Verdict::Bad, "Some card"));
        assert!(facts[0].advice.as_deref().unwrap().contains(says), "{stop}");
    }
}

#[test]
fn the_rail_counts_the_steps_and_marks_the_done_ones() {
    let mut app = App::for_test();
    app.game = State::Found("1");
    let texts = |step| {
        let mut s = Scene::new(Hot::default());
        rail(step, &app, &mut s, Frame::SMALLEST);
        s.shapes.into_iter().filter_map(|x| if let super::super::scene::Shape::Text { text, .. } = x { Some(text) } else { None }).collect::<Vec<_>>()
    };
    let first = texts(Step::Folder);
    for wanted in ["1", "2", "3", "4", words::guide_step_folder(), words::guide_step_pc(), words::guide_step_files(), words::guide_step_prepare()] {
        assert!(first.iter().any(|t| t == wanted), "{wanted}: {first:?}");
    }
    let last = texts(Step::Prepare);
    assert_eq!(last.iter().filter(|t| *t == "\u{2713}").count(), 3, "{last:?}");
    assert!(last.iter().any(|t| t == "4"));
}
