use std::path::Path;

use crate::layout::Layer;
use crate::manifest::Target;
use crate::order::LoadOrder;
use crate::{Mode, Status, scan};

fn target() -> Target {
    Target { title: "gta6".into(), platform: "xbox-series".into(), build: "1.0.2.1".into(), program: "3.0.0".into() }
}

const ALL: Mode<'static> = Mode { unpack: false, no_mods: false, served: &Layer::ALL };

fn a_mod(mods: &Path, folder: &str, fields: &str) {
    let dir = mods.join(folder).join("data").join("common");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("shared.xml"), folder).unwrap();
    std::fs::write(mods.join(folder).join("mod.json"), format!("{{ \"schema\": \"openrage-mod/1\" {fields} }}")).unwrap();
}

fn ids(mods: &Path) -> Vec<String> {
    scan(mods, &target(), &ALL).active().map(|m| m.manifest.id.clone()).collect()
}

#[test]
fn folder_names_then_the_players_list_then_the_mods_wishes() {
    let dir = tempfile::tempdir().unwrap();
    let mods = dir.path().join("mods");
    a_mod(&mods, "Bravo", "");
    a_mod(&mods, "alpha", "");
    a_mod(&mods, "charlie", "");
    assert_eq!(ids(&mods), ["alpha", "bravo", "charlie"]);
    std::fs::write(mods.join("load_order.json"), r#"{ "schema": "openrage-load-order/1", "order": ["charlie", { "id": "alpha", "enabled": false }] }"#).unwrap();
    assert_eq!(ids(&mods), ["charlie", "bravo"]);
    // A mod's own wish moves it within the list.
    a_mod(&mods, "charlie", ", \"load_after\": [\"bravo\"]");
    assert_eq!(ids(&mods), ["bravo", "charlie"]);
    a_mod(&mods, "bravo", ", \"load_before\": [\"alpha\"], \"load_after\": [\"charlie\"]");
    let s = scan(&mods, &target(), &ALL);
    assert!(s.notes.iter().any(|n| n.text.name == "mods.order.cycle"), "bravo and charlie wait for each other");
    assert_eq!(s.order.len(), 2);
    // The last of the order wins the shared file.
    let winner = s.index.data_for("common:/shared.xml").unwrap().owner;
    assert_eq!(winner, *s.order.last().unwrap());
}

#[test]
fn needs_conflicts_and_twins() {
    let dir = tempfile::tempdir().unwrap();
    let mods = dir.path().join("mods");
    a_mod(&mods, "a-base", "");
    a_mod(&mods, "b-rival", ", \"conflicts\": [\"a-base\"]");
    a_mod(&mods, "c-addon", ", \"requires\": [\"b-rival\"]");
    a_mod(&mods, "d-twin", ", \"id\": \"a-base\"");
    a_mod(&mods, "e-early", ", \"requires\": [\"z-late\"]");
    a_mod(&mods, "z-late", "");
    let s = scan(&mods, &target(), &ALL);
    let status = |folder: &str| s.mods.iter().find(|m| m.folder == folder).unwrap().status;
    assert_eq!(status("b-rival"), Status::DeclaredConflict);
    assert_eq!(status("c-addon"), Status::MissingDependency, "its needed mod was left out");
    assert_eq!(status("d-twin"), Status::DuplicateId);
    let order: Vec<&str> = s.active().map(|m| m.folder.as_str()).collect();
    assert_eq!(order, ["a-base", "z-late", "e-early"], "a needed mod comes first");
    let said = s.sentences().join("\n");
    assert!(said.contains("\"c-addon\" is not used: it needs the mod \"b-rival\""));
    assert!(said.contains("\"b-rival\" is not used: it says it cannot run together with \"a-base\""));
}

#[test]
fn the_players_switches_and_moves_are_kept_in_the_standards_file() {
    let dir = tempfile::tempdir().unwrap();
    let mods = dir.path().join("mods");
    a_mod(&mods, "one", "");
    a_mod(&mods, "two", ", \"enabled\": false");
    a_mod(&mods, "three.disabled", "");
    assert_eq!(ids(&mods), ["one"]);
    let known = ["one", "three", "two"].map(str::to_owned);
    crate::set_enabled(&mods, &known, "two", true).unwrap();
    crate::set_enabled(&mods, &known, "three", true).unwrap();
    crate::set_enabled(&mods, &known, "one", false).unwrap();
    assert_eq!(ids(&mods), ["three", "two"], "a switch does not move a mod");
    assert!(crate::shift(&mods, &ids(&mods), "two", -1).unwrap());
    assert_eq!(ids(&mods), ["two", "three"]);
    assert!(crate::shift(&mods, &ids(&mods), "two", -1).unwrap());
    assert!(!crate::shift(&mods, &ids(&mods), "two", -1).unwrap(), "already first");
    let file = LoadOrder::read(&mods).unwrap().unwrap();
    assert_eq!(LoadOrder::parse(&file.text()).unwrap(), file);
    // A file that cannot be read is said, and folder names decide.
    std::fs::write(mods.join("load_order.json"), "{").unwrap();
    let s = scan(&mods, &target(), &ALL);
    assert_eq!(s.notes[0].text.name, "mods.order.not-read");
    assert_eq!(s.order.len(), 1);
    // The next switch writes a new list and keeps the old file beside it.
    crate::set_enabled(&mods, &known, "one", false).unwrap();
    assert!(ids(&mods).is_empty());
    assert_eq!(std::fs::read_to_string(mods.join("load_order.json.old1")).unwrap(), "{");
}

#[test]
fn off_and_on_again_leaves_the_order_and_outlives_the_mod() {
    let dir = tempfile::tempdir().unwrap();
    let mods = dir.path().join("mods");
    for name in ["alpha", "bravo", "charlie"] {
        a_mod(&mods, name, "");
    }
    let known: Vec<String> = scan(&mods, &target(), &ALL).mods.iter().map(|m| m.manifest.id.clone()).collect();
    crate::set_enabled(&mods, &known, "charlie", false).unwrap();
    assert_eq!(ids(&mods), ["alpha", "bravo"]);
    crate::set_enabled(&mods, &known, "charlie", true).unwrap();
    assert_eq!(ids(&mods), ["alpha", "bravo", "charlie"], "the last one still wins a shared file");
    // A mod that goes and comes back keeps its switch; a new one is on.
    crate::set_enabled(&mods, &known, "bravo", false).unwrap();
    std::fs::rename(mods.join("bravo"), dir.path().join("bravo")).unwrap();
    a_mod(&mods, "delta", "");
    assert_eq!(ids(&mods), ["alpha", "charlie", "delta"]);
    std::fs::rename(dir.path().join("bravo"), mods.join("bravo")).unwrap();
    assert_eq!(ids(&mods), ["alpha", "charlie", "delta"]);
}

#[test]
fn a_mods_state_and_its_reasons_are_told_apart() {
    let dir = tempfile::tempdir().unwrap();
    let mods = dir.path().join("mods");
    a_mod(&mods, "a", "");
    a_mod(&mods, "b", "");
    a_mod(&mods, "c", ", \"requires\": [\"absent\"]");
    a_mod(&mods, "d.disabled", "");
    let s = scan(&mods, &target(), &ALL);
    let state = |at: usize| s.state_of(at).sentence();
    assert_eq!([state(0), state(1), state(2), state(3)], ["Used, number 1 of 2 in the order", "Used, number 2 of 2 in the order", "Not used", "Off"]);
    let reasons = |at: usize| s.reasons(at).iter().map(crate::Said::sentence).collect::<Vec<_>>();
    assert_eq!(reasons(0), ["1 of its files are taken from \"b\" instead, which comes later in the order."]);
    assert!(reasons(1).is_empty() && reasons(3).is_empty());
    assert!(reasons(2)[0].contains("needs the mod \"absent\""));
    assert_eq!(s.mods.iter().map(|m| m.wanted).collect::<Vec<_>>(), [true, true, true, false]);
}
