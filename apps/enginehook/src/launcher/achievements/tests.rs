use enginehook_hle::modules::achievements::store::Progress;
use enginehook_settings::achievements::pictures::Picture;

use super::super::app::App;
use super::Achievements;

/// The page's states: for the checks every page goes through.
pub(in super::super) fn states() -> Vec<(String, App)> {
    let app = |edit: &dyn Fn(&mut Achievements)| {
        let mut app = App::for_test();
        edit(&mut app.achievements);
        app
    };
    let some = |a: &mut Achievements| {
        a.entries.extend([
            (1, Progress { percent: 100, unlocked: Some(1_798_639_680), found: true }),
            (2, Progress { percent: 100, unlocked: Some(1_798_000_000), found: false }),
            (13, Progress { percent: 1, unlocked: None, found: false }),
            (30, Progress { percent: 100, unlocked: Some(1_798_000_000), found: false }),
            (54, Progress { percent: 99, unlocked: None, found: false }),
        ]);
    };
    vec![
        ("achievements none".into(), app(&|_| {})),
        ("achievements some".into(), app(&some)),
        ("achievements all".into(), app(&|a| a.entries.extend(enginehook_settings::achievements::ALL.iter().map(|a| (a.id, Progress { percent: 100, unlocked: Some(1_798_639_680), found: true }))))),
        ("achievements hidden shown".into(), {
            let mut app = app(&some);
            app.settings.as_mut().unwrap().show_hidden_achievements = true;
            app
        }),
        ("achievements asks".into(), app(&|a| a.asks = true)),
        ("achievements damaged".into(), app(&|a| {
            some(a);
            a.fault = Some(super::words::damaged(12_345));
        })),
        ("achievements unreadable".into(), app(&|a| a.fault = Some(super::words::unreadable(&enginehook_hle::modules::achievements::store::Fault::Form("3".into()))))),
    ]
}

fn scene(app: &App) -> super::super::scene::Scene {
    let mut s = super::super::scene::Scene::new(Default::default());
    super::page::build(app, 0, &mut s, super::super::canvas::Rect::new(0, 0, 752, 598));
    s
}

/// The page's pictures, in its order.
fn pictures(app: &App) -> Vec<Picture> {
    scene(app).shapes.iter().filter_map(|shape| if let super::super::scene::Shape::Picture { picture, .. } = shape { Some(*picture) } else { None }).collect()
}

/// What the page says, in one text.
fn said(app: &App) -> String {
    scene(app).shapes.iter().filter_map(|shape| if let super::super::scene::Shape::Text { text, .. } = shape { Some(text.as_str()) } else { None }).collect::<Vec<_>>().join("\n")
}

#[test]
fn a_hidden_one_says_nothing_of_itself_until_it_is_unlocked_or_shown() {
    use enginehook_settings::achievements::ALL;
    let mut app = App::for_test();
    let hidden = |app: &App, unlocked: &[u32]| {
        let said = said(app);
        for known in &ALL {
            let covered = known.hidden && !unlocked.contains(&known.id) && !app.settings_or_default().show_hidden_achievements;
            for text in [known.name, known.about] {
                assert_eq!(said.lines().any(|line| line == text.english()), !covered, "{}", known.id);
            }
        }
        let covers = pictures(app).into_iter().filter(|p| *p == Picture::Covered).count();
        assert_eq!(covers, said.matches("Hidden achievement").count(), "the same ones have the covered picture");
        covers
    };
    assert_eq!(hidden(&app, &[]), 28);
    app.achievements.entries.insert(6, Progress { percent: 100, unlocked: Some(1), found: false });
    app.achievements.entries.insert(7, Progress { percent: 50, unlocked: None, found: false });
    assert_eq!(hidden(&app, &[6]), 27);
    assert!(said(&app).contains("1 of 55 unlocked \u{B7} 50 of 1000 G"));
    app.settings.as_mut().unwrap().show_hidden_achievements = true;
    assert_eq!(hidden(&app, &[6]), 0);
}

#[test]
fn the_page_reads_the_file_and_never_writes_it() {
    let dir = tempfile::tempdir().unwrap();
    assert!(Achievements::load(dir.path()).entries.is_empty());
    let path = enginehook_host::layout::achievements(dir.path());
    std::fs::create_dir(path.parent().unwrap()).unwrap();
    for (text, unlocked, known, fault) in [
        ("enginehook-achievements 1 0123ABCD\n7 100 1798639680\n12 40 -\nend 2\n", 1, 2, None),
        ("enginehook-achievements 2 0123ABCD\n7 100 1798639680 save\n12 40 -\n1000 100 1798639680 game\nend 3\n", 2, 3, None),
        ("enginehook-achievements 1 0123ABCD\n7 100 1798639680\n12 4", 1, 1, Some("line 3")),
        ("enginehook-achievements 9 0123ABCD\n", 0, 0, Some("form")),
    ] {
        std::fs::write(&path, text).unwrap();
        let read = Achievements::load(dir.path());
        assert_eq!((read.unlocked(), read.entries.len()), (unlocked, known), "{text}");
        assert_eq!(read.fault.is_some(), fault.is_some());
        assert!(fault.is_none_or(|part| read.fault.unwrap().contains(part)));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        assert_eq!(std::fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
    }
}
