//! What the settings file says of its settings, and how an older one gets it.

use std::collections::HashMap;
use std::path::PathBuf;

use enginehook_text::Lang;

use super::items::{self, Item};
use super::{EXAMPLE, FILE_NAME, FileError, OTHERS, bring_up_to_date, load, load_all, merged, parse, parse_all, render, save};
use crate::fixes::Fix;
use crate::knobs::KNOBS;
use crate::menu::{Row, Tab};
use crate::model::{Field, FpsCap, Settings};

/// The comment lines right above each setting of `text`, its examples among them.
fn blocks(text: &str) -> HashMap<String, Vec<String>> {
    let mut found = HashMap::new();
    for block in text.split("\n\n") {
        let lines: Vec<&str> = block.lines().collect();
        let comments: Vec<String> = lines.iter().filter(|l| l.starts_with('#')).map(|l| (*l).to_owned()).collect();
        let live = lines.iter().find(|line| !line.starts_with('#')).copied();
        // One that is not set stands there as `#key = value`.
        let unset = || lines.iter().find_map(|line| line.strip_prefix('#').filter(|line| !line.starts_with([' ', '#'])));
        if let Some((key, _)) = live.or_else(unset).and_then(|line| line.split_once(" =")) {
            assert!(found.insert(key.to_owned(), comments).is_none(), "{key} stands twice");
        }
    }
    found
}

/// A row that turned out to do nothing: its line is no fault, is not lost and says
/// nothing, and the line the program wrote for it goes.
#[test]
fn a_line_of_a_row_without_effect_stays_and_is_no_fault() {
    let old = "defaults = 2\n# mine, on water\ntitle.water_lighting = low # calm\ntitle.hair = low\n#title.vehicle_textures = high\ntitle.reflections = medium\ntitle.hd_vehicles = 4\n";
    let read = parse_all(old);
    assert!(read.wrong.is_empty() && read.unknown.is_empty() && read.first_unused().is_none(), "{read:?}");
    assert_eq!(read.settings.title.iter().flatten().count(), 3);
    let mut settings = read.settings.clone();
    settings.fps_cap = crate::model::FpsCap::whole(120);
    let text = merged(&settings, &read);
    assert!(text.contains(&format!("{OTHERS}\n# mine, on water\ntitle.water_lighting = low # calm\n")), "{text}");
    assert!(text.contains("\ntitle.reflections = medium\n") && text.contains("\ntitle.hd_vehicles = 4\n"), "an old word for the same choice stays");
    assert!(!text.contains("vehicle_textures"));
    assert!(text.contains("##   medium: the same as high\n##   ultra: the same as high\n"));
    let again = parse_all(&text);
    assert_eq!((&again.settings, merged(&settings, &again)), (&settings, text));
}

#[test]
fn every_setting_stands_in_the_file_with_its_words_values_and_an_example() {
    let text = render(&Settings::default());
    let mut blocks = blocks(&text);
    assert!(blocks.remove(super::DEFAULTS_KEY).is_some());
    for (key, item) in items::all() {
        let lines = blocks.remove(key).unwrap_or_else(|| panic!("{key} is not in the file"));
        assert!(lines[0].len() > 12 && !lines[0].contains("Values"), "{key} says what it is: {lines:?}");
        assert_eq!(lines.iter().filter(|line| line.starts_with("## Values: ")).count(), 1, "{key}");
        assert_eq!(lines.iter().filter(|line| line.starts_with("## Default: ")).count(), 1, "{key}");
        for example in item.examples() {
            let line = format!("{key} = {example}");
            assert!(lines.iter().any(|l| *l == format!("## {EXAMPLE}{line}") || *l == format!("#{line}")), "{line}");
        }
        assert!((1..=2).contains(&item.examples().len()), "{key} has an example");
    }
    assert!(blocks.is_empty(), "{:?} are no settings", blocks.keys());
}

#[test]
fn every_value_and_every_example_the_file_names_can_be_read() {
    let default = Settings::default();
    for (key, item) in items::all() {
        for value in item.list().into_iter().chain(item.examples()) {
            let read = parse(&format!("defaults = 2\n{key} = {value}")).unwrap_or_else(|e| panic!("{key} = {value}: {e}"));
            assert_eq!(parse(&render(&read)), Ok(read.clone()), "{key} = {value}: written and read back");
        }
        for example in item.examples() {
            let read = parse(&format!("defaults = 2\n{key} = {example}")).unwrap();
            assert_ne!(item.value(&read), item.value(&default), "{key} = {example} changes something");
        }
        assert!(parse(&format!("{key} = no such value")).is_err() || *key == "fsr4_dll_dir", "{key}");
    }
}

/// A line of the menu without a key would be a setting the file loses.
#[test]
fn every_row_of_the_menu_has_a_key_in_the_file() {
    let rows = Tab::ALL.into_iter().flat_map(|tab| tab.rows(true));
    for field in rows.filter_map(|row| if let Row::Set(field) = row { Some(field) } else { None }) {
        let there = items::all().iter().any(|(_, item)| *item == Item::Row(field));
        let wanted = match field {
            Field::Preset => false,
            Field::Title(index) => KNOBS[index].state.adjustable(),
            _ => true,
        };
        assert_eq!(there, wanted, "{field:?}");
    }
    assert_eq!(items::all().iter().filter(|(_, item)| matches!(item, Item::Fix(_))).count(), Fix::ALL.len());
}

#[test]
fn a_risk_and_a_setting_without_a_visible_effect_are_told() {
    let blocks = blocks(&render(&Settings::default()));
    for knob in KNOBS.iter().filter(|knob| knob.state.adjustable()) {
        let lines = blocks[&format!("title.{}", knob.key)].join("\n");
        let words = knob.state.why().into_iter().map(str::to_owned).chain(knob.risk.map(|why| format!("Risk: {}", why.english())));
        for words in words {
            assert!(lines.contains(&words), "title.{}: {words}", knob.key);
        }
    }
}

/// Without its `#` an example is not the setting a second time, which would
/// refuse the file; in the group for tests it sets it.
#[test]
fn an_example_without_its_mark_stops_nothing() {
    let text = render(&Settings::default());
    let bare = text.replace(&format!("## {EXAMPLE}"), EXAMPLE);
    let read = parse_all(&bare);
    assert!(read.settings == Settings::default() && read.wrong.is_empty() && read.unknown.len() > items::all().len() / 2);
    let set = text.replace("#rt_gather = off", "rt_gather = off");
    assert!(set != text && !parse(&set).unwrap().rt_gather);
}

/// The player's language is the menus'; the file has one.
#[test]
fn the_file_is_the_same_in_every_language() {
    let made = |lang| enginehook_text::in_language(lang, || render(&Settings::default()));
    assert!(made(Lang::En) == made(Lang::It));
}

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("enginehook-settings-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn an_older_file_gets_every_setting_and_keeps_its_values_and_other_lines() {
    let dir = folder("older");
    let path = dir.join(FILE_NAME);
    assert_eq!(bring_up_to_date(&path), Ok(false), "no file");
    assert!(!path.exists());
    let old = "# my own note\nfps_cap = 59.94\nupscaler = first_start\neffect_vignette = on\nspeed = 2\ntitle.hair = low\n";
    std::fs::write(&path, old).unwrap();
    let before = load(&path).unwrap();
    assert_eq!(before.fps_cap, FpsCap::parse("59.94").unwrap());
    assert_eq!(bring_up_to_date(&path), Ok(true));
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(parse(&text), Ok(before), "every value means what it meant");
    assert!(text.ends_with("\nspeed = 2\n") && text.contains("\n#hdr = off\n"), "not set before, not set now");
    assert!(text.contains("\n# my own note\nfps_cap = 59.94\n"), "{text}");
    assert!(!path.with_extension("ini.old1").exists(), "nothing was lost");
    assert_eq!(bring_up_to_date(&path), Ok(false), "once");
    // A line the player deleted comes back; there is nothing else to keep.
    std::fs::write(&path, text.replace("\n#hdr = off\n", "\n")).unwrap();
    assert_eq!(bring_up_to_date(&path), Ok(true));
    same(&std::fs::read_to_string(&path).unwrap(), &text);
    // The words of an earlier build cannot be told from notes: they go, and the file stays beside.
    let words = "# EngineHook settings (F10 in game)\ndefaults = 2\n# Frames per second\nfps_cap = 90 # mine\n";
    std::fs::write(&path, words).unwrap();
    assert_eq!(bring_up_to_date(&path), Ok(true));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("\nfps_cap = 90 # mine\n") && !text.contains("\n# Frames"));
    assert_eq!(std::fs::read_to_string(path.with_extension("ini.old1")).unwrap(), words);
    assert_eq!(bring_up_to_date(&path), Ok(false));
    // The key that the keys file takes over is still there for it.
    std::fs::write(&path, "frame_log_key = F12 # mine\n").unwrap();
    assert_eq!(bring_up_to_date(&path), Ok(true));
    assert_eq!(super::frame_log_key(&path), Some(enginehook_keys::bindings::Keys::of(&[0x7B])));
    // A file that cannot be read is the player's to correct.
    std::fs::write(&path, b"fps_cap = \xff\n").unwrap();
    assert!(matches!(bring_up_to_date(&path), Err(FileError::Io(why)) if why.contains(FILE_NAME)));
    assert_eq!(std::fs::read(&path).unwrap(), b"fps_cap = \xff\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_line_that_cannot_be_used_costs_only_itself() {
    let read = parse_all("fps_cap = many\nsubtitles = off\nhdr on\nspeed = 2\nhdr = on\nhdr = off\nlanguage = xx\nlanguage = it\nlanguage = yy\n");
    let told: Vec<String> = read.wrong.iter().map(FileError::told).collect();
    assert_eq!(
        told,
        [
            "line 1: fps_cap cannot be many; its default is used. It can be: auto, uncapped, or a number from 20 to 1000 with up to three decimals; 60 is usual".to_owned(),
            "line 3: expected key = value; the line is not used".to_owned(),
            "line 6: hdr given twice; the first line that can be read counts".to_owned(),
            format!("line 7: language cannot be xx; its default is used. It can be: {}", items::by_key("language").unwrap().allowed()),
            format!("line 9: language cannot be yy; its default is used. It can be: {}", items::by_key("language").unwrap().allowed()),
        ]
    );
    assert_eq!(read.unknown.iter().map(|u| (u.line, u.key.as_str())).collect::<Vec<_>>(), [(4, "speed")]);
    let wanted = parse("subtitles = off\nhdr = on\nlanguage = it\n").unwrap();
    assert_eq!(read.settings, wanted, "every other line counts");
    assert_eq!(read.first_unused().as_deref(), Some("line 1: fps_cap cannot be many (+5)"));
    assert_eq!(parse_all("a = 1").first_unused().as_deref(), Some("line 1: unknown key a"));
    assert_eq!(parse_all(&render(&wanted)).first_unused(), None);
}

/// Of each setting: a value it cannot have is named with those it can.
#[test]
fn a_wrong_value_of_any_setting_leaves_its_default() {
    for (key, item) in items::all().iter().filter(|(key, _)| key != "fsr4_dll_dir") {
        let read = parse_all(&format!("defaults = 2\n{key} = no such value\n"));
        assert_eq!(read.settings, Settings::default(), "{key}");
        let wanted = FileError::BadValue { line: 2, key: key.clone(), value: "no such value".into(), allowed: item.allowed() };
        assert_eq!(read.wrong, [wanted]);
    }
}

#[test]
fn a_wrong_line_stays_until_its_setting_is_chosen_and_then_in_a_copy() {
    let dir = folder("wrong-line");
    let path = dir.join(FILE_NAME);
    let _ = std::fs::remove_file(path.with_extension("ini.old1"));
    let lines = ["fps_cap = many", "hdr on", "subtitles = off", "subtitles = on"];
    std::fs::write(&path, lines.join("\n")).unwrap();
    let first = parse_all(&lines.join("\n"));
    assert_eq!(bring_up_to_date(&path), Ok(true));
    let mut settings = load(&path).unwrap();
    assert!(settings == first.settings && !settings.subtitles);
    settings.anti_lag = true;
    for _ in 0..2 {
        save(&path, &settings).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let read = load_all(&path).unwrap();
        assert_eq!((read.wrong.len(), &read.settings), (3, &settings), "still told: {text}");
        assert!(["fps_cap = many", "hdr on", "subtitles = on"].iter().all(|line| text.lines().filter(|l| l == line).count() == 1));
    }
    assert!(!path.with_extension("ini.old1").exists(), "nothing was lost");
    let before = std::fs::read_to_string(&path).unwrap();
    settings.fps_cap = FpsCap::whole(90);
    save(&path, &settings).unwrap();
    let now = load_all(&path).unwrap();
    assert_eq!((now.wrong.len(), now.settings), (2, settings));
    assert_eq!(std::fs::read_to_string(path.with_extension("ini.old1")).unwrap(), before);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The file with a note at every kind of place a player can put one.
fn noted() -> String {
    let mut text = String::from("# at the top\n");
    let file = render(&Settings::default());
    // One under the last setting would belong to the unknown line below.
    let last = file.lines().count() - 1;
    for (at, line) in file.lines().enumerate() {
        text.extend([line, "\n"]);
        if line.starts_with("##") || at % 7 == 0 && !line.is_empty() && at != last {
            text += &format!("# note {at}\n");
        }
    }
    let text = text.replace("\nfps_cap = 60\n", "\nfps_cap = 60   # no more\n").replace("\nhdr = off\n", "\n#hdr = off\n#hdr = on\n");
    text + "# about speed\nspeed = 2\n# at the end\n"
}

/// Tells the first line that differs, not two whole files.
fn same(left: &str, right: &str) {
    let (left, right) = (filled(left), filled(right));
    let at = left.iter().zip(&right).position(|(a, b)| a != b).unwrap_or(left.len().min(right.len()));
    let near = |lines: &[&str]| lines[at.saturating_sub(3)..(at + 3).min(lines.len())].join("\n");
    assert!(left == right, "line {at}:\n{}\n\nand not\n{}", near(&left), near(&right));
}

fn filled(text: &str) -> Vec<&str> {
    text.lines().filter(|line| !line.is_empty()).collect()
}

#[test]
fn a_save_changes_only_the_line_of_the_setting_that_changed() {
    let dir = folder("one-line");
    let path = dir.join(FILE_NAME);
    std::fs::write(&path, noted()).unwrap();
    // The line of another version goes under the program's heading for these, once.
    assert_eq!(bring_up_to_date(&path), Ok(true));
    let first = std::fs::read_to_string(&path).unwrap();
    let expected = noted().replace("# about speed", &format!("{}\n# about speed", super::OTHERS));
    same(&first, &expected);
    assert_eq!(bring_up_to_date(&path), Ok(false));
    let mut settings = load(&path).unwrap();
    save(&path, &settings).unwrap();
    same(&std::fs::read_to_string(&path).unwrap(), &first);
    settings.fps_cap = FpsCap::whole(90);
    save(&path, &settings).unwrap();
    let second = first.replace("\nfps_cap = 60   # no more\n", "\nfps_cap = 90   # no more\n");
    same(&std::fs::read_to_string(&path).unwrap(), &second);
    // One that was not set gets its line in the same place.
    settings.hdr = true;
    save(&path, &settings).unwrap();
    let third = std::fs::read_to_string(&path).unwrap();
    let differ = second.lines().zip(third.lines()).filter(|(a, b)| a != b).collect::<Vec<_>>();
    assert_eq!(differ, [("#hdr = on", "hdr = on")], "the other # line is a note");
    assert_eq!(load(&path), Ok(settings));
    // An update with other words: these are the new ones, the notes stay.
    let older = third.replace("## Values: ", "## It can be: ");
    std::fs::write(&path, &older).unwrap();
    assert_eq!(bring_up_to_date(&path), Ok(true));
    let after = std::fs::read_to_string(&path).unwrap();
    let mut both = [filled(&third), filled(&after)];
    both.iter_mut().for_each(|lines| lines.sort_unstable());
    assert_eq!(both[0], both[1]);
    assert!(!path.with_extension("ini.old1").exists());
    // Another editor's line ends are no reason to write.
    std::fs::write(&path, format!("\u{feff}{}", after.replace('\n', "\r\n"))).unwrap();
    assert_eq!(bring_up_to_date(&path), Ok(false));
    let _ = std::fs::remove_dir_all(&dir);
}

/// What is not set follows the default of each build, and a line means what it
/// meant when the one it hangs on changes.
#[test]
fn what_is_written_means_the_settings_whatever_was_there() {
    let dir = folder("means");
    let path = dir.join(FILE_NAME);
    let file = |text: &str| {
        std::fs::write(&path, text).unwrap();
        bring_up_to_date(&path).unwrap();
        load(&path).unwrap()
    };
    let there = |line: &str| std::fs::read_to_string(&path).unwrap().lines().any(|l| l == line);
    // The counter's size follows the text's until it is set.
    let mut settings = file("overlay_scale = 3\n");
    assert!(there("#counter_size = large"));
    settings.overlay_scale = 1;
    save(&path, &settings).unwrap();
    assert_eq!(load(&path), Ok(settings));
    assert!(there("counter_size = large"));
    // 2880p without its upscaler, whose line is wrong: it is there when that is corrected.
    let mut settings = file("internal_resolution = 2880p\nupscaler = fsrr\n");
    assert!(there("internal_resolution = 2880p") && there("upscaler = fsrr"));
    settings.subtitles = false;
    save(&path, &settings).unwrap();
    assert!(there("internal_resolution = 2880p") && there("upscaler = fsrr"));
    assert_eq!(load(&path), Ok(settings.clone()));
    settings.upscaler = crate::model::Upscaler::Temporal;
    save(&path, &settings).unwrap();
    assert_eq!(load(&path), Ok(settings), "chosen in the menu: what the menu shows");
    // A setting given twice, the second before others of the file: the first still counts.
    let settings = file("hdr = on\nhdr = off\nfps_cap = 90\n");
    assert!(settings.hdr && settings.fps_cap == FpsCap::whole(90));
    assert_eq!(load_all(&path).unwrap().wrong.len(), 1);
    // Every setting away from its default and back.
    for (key, item) in items::all() {
        let start = file("");
        let other = parse(&format!("defaults = 2\n{key} = {}\n", item.examples()[0])).unwrap();
        for wanted in [&other, &start] {
            save(&path, wanted).unwrap();
            assert_eq!(load(&path).as_ref(), Ok(wanted), "{key}");
            assert_eq!(bring_up_to_date(&path), Ok(false), "{key}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}
