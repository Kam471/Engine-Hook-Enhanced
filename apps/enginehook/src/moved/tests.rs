use std::collections::BTreeMap;

use enginehook_cache::{Cache, Identity, Key, measure_all};

use super::*;

const PRODUCER: &str = "moved-tests";

fn identity(version: &str) -> Identity {
    Identity { image_hash: "content-keyed".into(), producer: PRODUCER.into(), producer_version: version.into() }
}

fn put(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A store of `kind` with one entry per version, opened in this order.
fn fill(root: &Path, kind: &str, versions: &[&str]) {
    for (n, version) in versions.iter().enumerate() {
        let cache = Cache::open(root, kind, &identity(version), enginehook_cache::Config::default()).unwrap();
        cache.put(Key::from_content([n as u8; 16]), 1, 4, vec![n as u8; 4]).unwrap();
        cache.flush().unwrap();
    }
}

/// What the entry of version number `n` holds.
fn holds(root: &Path, kind: &str, version: &str, n: u8) -> bool {
    let cache = Cache::open(root, kind, &identity(version), enginehook_cache::Config::default()).unwrap();
    let mut out = Vec::new();
    cache.read_stored(Key::from_content([n; 16]), &mut out).unwrap().is_some() && out == [n; 4]
}

/// The game data folder of the version before, `old`.
fn earlier(old: &Path) {
    let folder = old.join("enginehook");
    fill(&folder, "assets", &["1", "2"]);
    fill(&folder, "pieces", &["1"]);
    fill(&folder, "mod-textures", &["1"]);
    fill(&folder, "shaders", &["1", "2", "3"]);
    for name in [
        "p2/recipes.log",
        "pipelines/cache.toml",
        "pipelines.epoch",
        "pso-list/precreate.list",
        "pso-list/other.pso-list",
        "shaders.device",
        "interface-programs",
        "screen-effect-programs",
        "assets-00000000000000aa.evicted/store.data",
    ] {
        put(&folder, name, name);
    }
    for name in ["images/title.bin", "temp/00000001/t", "driver-cache-names.txt"] {
        put(old, name, name);
    }
}

const NOW: [(&str, &str); 11] = [
    ("assets/shaders/p2/recipes.log", "p2/recipes.log"),
    ("compiled/pipelines/cache.toml", "pipelines/cache.toml"),
    ("compiled/pipelines.epoch", "pipelines.epoch"),
    ("compiled/pipeline-lists/precreate.list", "pso-list/precreate.list"),
    ("compiled/pipeline-lists/other.pso-list", "pso-list/other.pso-list"),
    ("assets/shaders/shaders.device", "shaders.device"),
    ("assets/shaders/interface-programs", "interface-programs"),
    ("assets/shaders/screen-effect-programs", "screen-effect-programs"),
    ("assets/textures-00000000000000aa.evicted/store.data", "assets-00000000000000aa.evicted/store.data"),
    ("assets/program/title.bin", "images/title.bin"),
    ("compiled/driver-cache-names.txt", "driver-cache-names.txt"),
];

fn is_moved(new: &Path) {
    for (name, text) in NOW {
        assert_eq!(std::fs::read_to_string(new.join(name)).unwrap_or_default(), text, "{name}");
    }
    assert_eq!(std::fs::read_to_string(new.join("temp/00000001/t")).unwrap(), "temp/00000001/t");
    let assets = new.join("assets");
    // The order of use is the old one: the last opened stays first.
    let order = enginehook_cache::read_sealed(&assets.join("textures.recent"), 1).unwrap();
    let enginehook_cache::Sealed::Payload(order) = order else { panic!("no order of use") };
    let order = String::from_utf8(order).unwrap();
    assert!(order.lines().count() == 2 && order.starts_with("textures-") && order.ends_with("\ntextures"), "{order}");
    assert!(holds(&assets, "textures", "1", 0) && holds(&assets, "textures", "2", 1) && holds(&assets, "world", "1", 0));
    assert!(holds(&assets, "mod-textures", "1", 0), "what is prepared of the mods' pictures");
    assert_eq!(measure_all(&assets.join("shaders"), "shaders").unwrap().generations, 3);
}

fn tree(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let files = walkdir::WalkDir::new(root).into_iter().map(Result::unwrap).filter(|e| e.file_type().is_file());
    files.map(|e| (e.path().strip_prefix(root).unwrap().to_owned(), std::fs::read(e.path()).unwrap())).collect()
}

fn config(dir: &Path) -> Config {
    Config { data_dir: dir.join("data"), game_data_dir: dir.join("data"), file: dir.join(layout::CONFIG), program_dir: dir.to_owned(), ..Config::default() }
}

#[test]
fn the_old_folder_in_the_data_folder_gets_the_new_names() {
    let dir = tempfile::tempdir().unwrap();
    let config = config(dir.path());
    let data = &config.data_dir;
    earlier(&data.join("cache"));
    for name in SETTINGS {
        put(data, name, name);
    }
    put(data, "saves/1/save", "mine");
    assert!(!bring(&config).unwrap(), "no settings file to change");
    is_moved(data);
    for name in SETTINGS {
        assert_eq!(std::fs::read_to_string(data.join("settings").join(name)).unwrap(), name);
        assert!(!data.join(name).exists());
    }
    assert_eq!(std::fs::read_to_string(data.join("saves/1/save")).unwrap(), "mine");
    // Of the old folder only the file that stops an earlier version is left.
    let left: Vec<_> = tree(&data.join("cache")).into_keys().collect();
    assert_eq!(left, [PathBuf::from("enginehook")]);
    let before = tree(data);
    bring(&config).unwrap();
    assert_eq!(tree(data), before, "a second start changes nothing");
}

#[test]
fn the_achievements_go_to_the_saves_and_none_is_lost() {
    let dir = tempfile::tempdir().unwrap();
    let config = config(dir.path());
    let data = &config.data_dir;
    let aside = "enginehook-achievements.damaged-20261230-140800.txt";
    put(data, layout::ACHIEVEMENTS, "mine");
    put(data, aside, "half");
    put(data, "enginehook-achievements.txt.77.tmp", "of a program that writes");
    bring(&config).unwrap();
    let now = |name: &str| std::fs::read_to_string(data.join("saves").join(name)).unwrap_or_default();
    assert_eq!((now(layout::ACHIEVEMENTS).as_str(), now(aside).as_str()), ("mine", "half"));
    assert_eq!(layout::achievements(data), data.join("saves").join(layout::ACHIEVEMENTS));
    assert!(!data.join(layout::ACHIEVEMENTS).exists() && !data.join(aside).exists());
    assert!(data.join("enginehook-achievements.txt.77.tmp").exists());
    // An earlier version was used again: its file stays for the store, which joins the two.
    put(data, layout::ACHIEVEMENTS, "of the earlier version");
    bring(&config).unwrap();
    assert_eq!(now(layout::ACHIEVEMENTS), "mine");
    assert_eq!(std::fs::read_to_string(data.join(layout::ACHIEVEMENTS)).unwrap(), "of the earlier version");
}

#[test]
fn a_folder_the_player_named_is_changed_in_its_place() {
    let dir = tempfile::tempdir().unwrap();
    let old = dir.path().join("fast");
    earlier(&old);
    put(&old, "enginehook/enginehook-summary.tsv", "no version names it");
    std::fs::write(dir.path().join(layout::CONFIG), "[paths]\ncache_dir = 'fast'\n").unwrap();
    let config = Config {
        game_data_dir: old.clone(),
        game_data_from: Chosen::File("cache_dir"),
        source: Some(dir.path().join(layout::CONFIG)),
        ..config(dir.path())
    };
    assert!(bring(&config).unwrap());
    is_moved(&old);
    assert_eq!(std::fs::read_to_string(&config.file).unwrap(), "[paths]\ngame_data_dir = 'fast'\n");
    assert_eq!(std::fs::read_to_string(old.join(LEFT).join("enginehook-summary.tsv")).unwrap(), "no version names it");
    // The player deletes the converted data: this version converts again here.
    std::fs::remove_dir_all(old.join("assets")).unwrap();
    bring(&Config { game_data_from: Chosen::File("game_data_dir"), source: None, ..config }).unwrap();
}

/// Every place where the move can be cut, between two renames.
#[test]
fn a_move_that_was_cut_goes_on_at_the_next_start() {
    let whole = tempfile::tempdir().unwrap();
    earlier(whole.path());
    let folder = whole.path().join("enginehook");
    let steps = stores(&folder, whole.path()).unwrap().len();
    assert_eq!(steps, 1 + 3 + 1 + 1 + 3 + 1 + 1, "the store, the generations and the removal in course");
    for cut in 0..=steps {
        let dir = tempfile::tempdir().unwrap();
        let config = config(dir.path());
        let old = config.data_dir.join("cache");
        earlier(&old);
        for (from, to) in stores(&old.join("enginehook"), &config.data_dir).unwrap().into_iter().take(cut) {
            rename(&from, &to).unwrap();
        }
        bring(&config).unwrap();
        is_moved(&config.data_dir);
    }
    // After the folder went and before the file was there.
    let dir = tempfile::tempdir().unwrap();
    let config = config(dir.path());
    let old = config.data_dir.join("cache");
    put(&old, "moving.lock", "");
    bring(&config).unwrap();
    assert!(old.join("enginehook").is_file() && !old.join("moving.lock").exists());
}

#[test]
fn a_store_in_both_places_stops_and_nothing_is_moved() {
    let dir = tempfile::tempdir().unwrap();
    let config = config(dir.path());
    let old = config.data_dir.join("cache");
    earlier(&old);
    put(&config.data_dir, "assets/world/store.data", "of the new version");
    let stores = |root: &Path| tree(root).into_iter().filter(|(path, _)| path.extension().is_none_or(|e| e != "lock")).collect::<BTreeMap<_, _>>();
    let before = stores(&config.data_dir);
    let error = bring(&config).unwrap_err().to_string();
    assert!(error.contains(TWICE), "{error}");
    assert_eq!(stores(&config.data_dir), before);
    // What a start makes again is no reason to stop.
    std::fs::remove_dir_all(config.data_dir.join("assets")).unwrap();
    put(&config.data_dir, "assets/program/title.bin", "newer");
    bring(&config).unwrap();
    assert_eq!(std::fs::read_to_string(config.data_dir.join("assets/program/title.bin")).unwrap(), "newer");
    assert_eq!(std::fs::read_to_string(old.join("images/title.bin")).unwrap(), "images/title.bin");
}

#[test]
fn a_program_that_uses_the_old_folder_is_waited_for() {
    let dir = tempfile::tempdir().unwrap();
    let config = config(dir.path());
    let folder = config.data_dir.join("cache/enginehook");
    earlier(&config.data_dir.join("cache"));
    std::thread::scope(|s| {
        let playing = Cache::open(&folder, "pieces", &identity("1"), enginehook_cache::Config::default()).unwrap();
        let moving = s.spawn(|| bring(&config));
        std::thread::sleep(Duration::from_millis(300));
        assert!(!moving.is_finished() && folder.join("assets").is_dir() && !config.data_dir.join("assets").exists());
        drop(playing);
        moving.join().unwrap().unwrap();
    });
    is_moved(&config.data_dir);
}

#[test]
fn the_new_places_are_those_the_program_opens() {
    let root = Path::new("root");
    assert_eq!(root.join(SHADERS), layout::shaders(root));
    assert_eq!(root.join(layout::COMPILED), layout::compiled(root));
}

/// What an earlier version does first: it makes its folder.
#[test]
fn an_earlier_version_cannot_make_its_folder_again() {
    let dir = tempfile::tempdir().unwrap();
    let config = config(dir.path());
    earlier(&config.data_dir.join("cache"));
    bring(&config).unwrap();
    assert!(std::fs::create_dir_all(config.data_dir.join("cache/enginehook")).is_err());
}

#[test]
fn the_old_default_folder_named_after_the_move_is_a_stop() {
    let dir = tempfile::tempdir().unwrap();
    let ours = config(dir.path());
    let old = ours.data_dir.join("cache");
    earlier(&old);
    bring(&ours).unwrap();
    let named = Config { game_data_dir: old.clone(), game_data_from: Chosen::Env("ENGINEHOOK_CACHE_DIR"), ..ours };
    assert!(bring(&named).unwrap_err().to_string().contains(ELSEWHERE));
    // The other way round: it got its new names where it was.
    let dir = tempfile::tempdir().unwrap();
    let ours = config(dir.path());
    let old = ours.data_dir.join("cache");
    earlier(&old);
    bring(&Config { game_data_dir: old.clone(), game_data_from: Chosen::Env("ENGINEHOOK_CACHE_DIR"), ..ours.clone() }).unwrap();
    is_moved(&old);
    assert!(bring(&ours).unwrap_err().to_string().contains(ELSEWHERE));
}

/// Another data folder with the game data of the player's, as a test run has it.
#[test]
fn a_named_data_folder_that_was_not_moved_yet_is_moved() {
    let dir = tempfile::tempdir().unwrap();
    let ours = config(dir.path());
    let theirs = dir.path().join("theirs");
    earlier(&theirs.join("cache"));
    put(&theirs, "enginehook-settings.ini", "theirs");
    let named = Config { game_data_dir: theirs.clone(), game_data_from: Chosen::Env("ENGINEHOOK_GAME_DATA_DIR"), ..ours };
    bring(&named).unwrap();
    is_moved(&theirs);
    assert!(theirs.join("enginehook-settings.ini").is_file(), "its settings are moved by its own start");
}

#[test]
fn a_new_data_folder_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    let config = config(dir.path());
    bring(&config).unwrap();
    assert!(!config.data_dir.exists());
}

/// The keys file gets the program's own keys where it is now, and the key of the frame log
/// from the settings file that was moved beside it.
#[test]
fn older_keys_and_the_frame_logs_key_are_found_in_the_new_place() {
    use enginehook_keys::bindings::{self, Action, Keys, Read};
    let dir = tempfile::tempdir().unwrap();
    let config = config(dir.path());
    put(&config.data_dir, enginehook_settings::file::FILE_NAME, "frame_log_key = F12\n");
    put(&config.data_dir, layout::KEYS, "Format = 4\nY = G\n");
    bring(&config).unwrap();
    let keys = config.settings_dir().join(layout::KEYS);
    let record = || enginehook_settings::file::frame_log_key(&keys.with_file_name(enginehook_settings::file::FILE_NAME));
    assert!(bindings::bring_up_to_date(&keys, record).unwrap());
    let read = Read::of(&std::fs::read_to_string(&keys).unwrap());
    assert_eq!((read.bindings.keys(Action::RecordFrames), read.bindings.keys(Action::Y)), (&Keys::of(&[0x7B]), &Keys::of(&[b'G'])));
    let left: Vec<_> = std::fs::read_dir(&config.data_dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(left, [layout::SETTINGS], "nothing is written in the old place");
}
