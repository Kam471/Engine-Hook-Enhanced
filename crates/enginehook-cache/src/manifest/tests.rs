use super::*;
use crate::{AssetStore, Key};

fn id(v: &str) -> Identity {
    Identity { image_hash: "abc".into(), producer: "converter".into(), producer_version: v.into() }
}

#[test]
fn another_identity_gets_its_own_folder() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    prepare_root(root, &id("1")).unwrap();
    let assets = prepare_kind(root, "assets", &id("1")).unwrap();
    let shaders = prepare_kind(root, "shaders", &id("1")).unwrap();
    std::fs::write(assets.join("keep.bin"), b"x").unwrap();
    std::fs::write(shaders.join("keep.bin"), b"y").unwrap();

    // Same identity: nothing is cleared.
    prepare_kind(root, "assets", &id("1")).unwrap();
    assert!(assets.join("keep.bin").exists());

    // New converter version: an empty folder beside, nothing removed.
    let next = prepare_kind(root, "assets", &id("2")).unwrap();
    assert_ne!(next, assets);
    assert!(next.join("cache.toml").exists() && !next.join("keep.bin").exists());
    assert!(assets.join("keep.bin").exists());
    assert!(assets.join("cache.toml").exists());
    assert!(shaders.join("keep.bin").exists());
}

#[test]
fn unknown_root_layout_is_refused_not_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    prepare_root(root, &id("1")).unwrap();
    let text = std::fs::read_to_string(root.join("cache.toml")).unwrap().replace("layout_version = 1", "layout_version = 99");
    std::fs::write(root.join("cache.toml"), text).unwrap();
    assert_eq!(prepare_root(root, &id("1")), Err(CACHE_LAYOUT_UNKNOWN));
}

#[test]
fn root_records_a_new_image() {
    let dir = tempfile::tempdir().unwrap();
    prepare_root(dir.path(), &id("1")).unwrap();
    prepare_root(dir.path(), &id("2")).unwrap();
    let text = std::fs::read_to_string(dir.path().join("cache.toml")).unwrap();
    assert!(text.contains("producer_version = \"2\""));
}

/// What can happen to a manifest; `Held` lasts as long as its guard.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Harm {
    Missing,
    Empty,
    Cut,
    Garbage,
    Zeros,
    NoText,
    OtherLetter,
    Held,
    AFolder,
}

const LOST: [Harm; 7] = [Harm::Missing, Harm::Empty, Harm::Cut, Harm::Garbage, Harm::Zeros, Harm::NoText, Harm::OtherLetter];
const UNREAD: [Harm; 2] = [Harm::Held, Harm::AFolder];

fn harm(path: &Path, harm: Harm) -> Option<std::fs::File> {
    let text = std::fs::read(path).unwrap();
    let write = |bytes: &[u8]| std::fs::write(path, bytes).unwrap();
    match harm {
        Harm::Missing => std::fs::remove_file(path).unwrap(),
        Harm::Empty => write(b""),
        Harm::Cut => write(&text[..text.len() / 2]),
        Harm::Garbage => write(b"garbage = ["),
        Harm::Zeros => write(&vec![0; text.len()]),
        Harm::NoText => write(&[0xFF; 90]),
        Harm::OtherLetter => write(String::from_utf8(text).unwrap().replace("converter", "convexter").as_bytes()),
        Harm::Held => {
            let mut options = std::fs::OpenOptions::new();
            options.read(true);
            #[cfg(windows)]
            std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, 0);
            return Some(options.open(path).unwrap());
        }
        Harm::AFolder => {
            std::fs::remove_file(path).unwrap();
            std::fs::create_dir(path).unwrap();
        }
    }
    None
}

const PAYLOADS: usize = 50;

/// A finished store of [`PAYLOADS`] payloads for `version`, and its folder.
fn filled(root: &Path, version: &str) -> PathBuf {
    let store = AssetStore::open_write(root, "world", &id(version)).unwrap();
    for n in 0..PAYLOADS as u8 {
        store.put_wait(Key::from_content([n; 16]), 1, 4, vec![n; 1000]).unwrap();
    }
    store.finish().unwrap();
    store.dir().to_owned()
}

/// Opens for play, then for a conversion: how many payloads each finds.
fn opens(root: &Path, version: &str) -> [Result<usize, Refusal>; 2] {
    [AssetStore::open_read(root, "world", &id(version)).map(|s| s.len()), AssetStore::open_write(root, "world", &id(version)).map(|s| s.len())]
}

/// The bytes of every file of the store but its manifests.
fn payload(dir: &Path) -> [Vec<u8>; 2] {
    ["store.data", "store.manifest"].map(|name| std::fs::read(dir.join(name)).unwrap())
}

#[test]
fn either_manifest_alone_opens_the_store_and_the_other_is_written_again() {
    for name in [FILE, COPY] {
        for case in LOST.into_iter().chain(UNREAD) {
            let root = tempfile::tempdir().unwrap();
            let dir = filled(root.path(), "1");
            let (before, whole) = (payload(&dir), std::fs::read(dir.join(name)).unwrap());
            let guard = harm(&dir.join(name), case);
            assert_eq!(opens(root.path(), "1"), [Ok(PAYLOADS); 2], "{name} {case:?}");
            drop(guard);
            assert_eq!(payload(&dir), before);
            if case != Harm::AFolder {
                assert_eq!(opens(root.path(), "1"), [Ok(PAYLOADS); 2]);
                assert_eq!(std::fs::read(dir.join(name)).unwrap(), whole, "{name} {case:?}");
            }
            // Another version still finds a folder of its own.
            assert_eq!(opens(root.path(), "2"), [Ok(0); 2]);
            assert_eq!(payload(&dir), before);
        }
    }
}

#[test]
fn a_store_nothing_names_is_a_stop_and_stays_as_it_is() {
    let root = tempfile::tempdir().unwrap();
    let dir = filled(root.path(), "1");
    let (before, whole) = (payload(&dir), std::fs::read(dir.join(FILE)).unwrap());
    for first in LOST.into_iter().chain(UNREAD) {
        for second in LOST.into_iter().chain(UNREAD) {
            for path in [dir.join(FILE), dir.join(COPY)] {
                let _ = std::fs::remove_dir(&path);
                std::fs::write(path, &whole).unwrap();
            }
            let _guards = [harm(&dir.join(FILE), first), harm(&dir.join(COPY), second)];
            let stop = if UNREAD.contains(&first) || UNREAD.contains(&second) { CACHE_IDENTITY_UNREAD } else { CACHE_IDENTITY_LOST };
            for version in ["1", "2"] {
                assert_eq!(opens(root.path(), version), [Err(stop); 2], "{first:?} {second:?}");
            }
            assert_eq!(payload(&dir), before);
        }
    }
}

#[test]
fn a_side_folder_is_named_by_its_name() {
    let root = tempfile::tempdir().unwrap();
    filled(root.path(), "1");
    let side = filled(root.path(), "2");
    let before = payload(&side);
    for name in [FILE, COPY] {
        std::fs::remove_file(side.join(name)).unwrap();
    }
    assert_eq!(opens(root.path(), "2"), [Ok(PAYLOADS); 2]);
    assert_eq!(read_identity(&side), Ok(Some(id("2"))));
    assert_eq!(payload(&side), before);
    // One that names another than its folder's name does is no one's to empty.
    write_identity(&side, &id("3")).unwrap();
    assert_eq!(opens(root.path(), "2"), [Err(CACHE_IDENTITY_LOST); 2]);
    assert_eq!(payload(&side), before);
}

/// A crash after each step of the write: one manifest is always whole.
#[test]
fn a_cut_write_leaves_one_of_the_two() {
    let root = tempfile::tempdir().unwrap();
    let dir = filled(root.path(), "1");
    let (new, before) = (std::fs::read(dir.join(FILE)).unwrap(), payload(&dir));
    let earlier = toml::to_string(&id("1")).unwrap();
    for (file, copy) in [(earlier.as_bytes(), None), (earlier.as_bytes(), Some(&new)), (&new, Some(&new))] {
        std::fs::write(dir.join(FILE), file).unwrap();
        std::fs::remove_file(dir.join(COPY)).unwrap();
        if let Some(copy) = copy {
            std::fs::write(dir.join(COPY), copy).unwrap();
        }
        for name in [FILE, COPY] {
            std::fs::write(dir.join(format!("{name}.tmp")), "image_").unwrap();
        }
        assert_eq!(opens(root.path(), "1"), [Ok(PAYLOADS); 2]);
        assert_eq!([FILE, COPY].map(|name| std::fs::read(dir.join(name)).unwrap()), [new.clone(), new.clone()]);
        assert_eq!(payload(&dir), before);
    }
    // A first start cut after the copy, or before it.
    for name in [FILE, COPY] {
        let root = tempfile::tempdir().unwrap();
        let dir = prepare_kind(root.path(), "world", &id("1")).unwrap();
        std::fs::remove_file(dir.join(name)).unwrap();
        assert_eq!(opens(root.path(), "1"), [Ok(0); 2]);
        for name in [FILE, COPY] {
            std::fs::remove_file(dir.join(name)).unwrap();
        }
        std::fs::remove_file(dir.join("store.data")).unwrap();
        assert_eq!(opens(root.path(), "1"), [Ok(0); 2]);
    }
}

/// The two ways across versions: a store of an earlier program is used as it
/// is, and what is written now reads the same to that program.
#[test]
fn earlier_programs_and_this_one_use_the_same_store() {
    let root = tempfile::tempdir().unwrap();
    let dir = filled(root.path(), "1");
    let before = payload(&dir);
    std::fs::write(dir.join(FILE), toml::to_string(&id("1")).unwrap()).unwrap();
    std::fs::remove_file(dir.join(COPY)).unwrap();
    assert_eq!(opens(root.path(), "1"), [Ok(PAYLOADS); 2]);
    assert_eq!(payload(&dir), before);
    for name in [FILE, COPY] {
        // The very read of the earlier programs.
        assert_eq!(toml::from_str::<Identity>(&std::fs::read_to_string(dir.join(name)).unwrap()), Ok(id("1")));
    }
}

#[test]
fn a_store_is_claimed_only_when_both_manifests_are_lost_and_something_proves_it() {
    let root = tempfile::tempdir().unwrap();
    let dir = filled(root.path(), "1");
    let claim = |version: &str, proves: bool| claim_kind(root.path(), "world", &id(version), &|_| proves);
    assert_eq!(claim("1", true), Ok(false), "its manifests are there");
    assert_eq!(claim("2", true), Ok(false), "it has no folder");
    for name in [FILE, COPY] {
        std::fs::remove_file(dir.join(name)).unwrap();
    }
    assert_eq!(claim("1", false), Ok(false));
    assert_eq!(opens(root.path(), "1"), [Err(CACHE_IDENTITY_LOST); 2]);
    assert_eq!(claim("1", true), Ok(true));
    assert_eq!(opens(root.path(), "1"), [Ok(PAYLOADS); 2]);
}

fn lose(dir: &Path) {
    for name in [FILE, COPY] {
        std::fs::remove_file(dir.join(name)).unwrap();
    }
}

fn find(root: &Path, version: &str) -> Option<Unnamed> {
    Unnamed::find(root, "world", &id(version)).unwrap()
}

#[test]
fn data_nothing_names_is_found_and_named_again() {
    let root = tempfile::tempdir().unwrap();
    assert!(find(root.path(), "1").is_none(), "no folder");
    let dir = filled(root.path(), "1");
    let before = payload(&dir);
    assert!(find(root.path(), "1").is_none() && find(root.path(), "2").is_none(), "its manifests say whose it is");
    lose(&dir);
    let found = find(root.path(), "1").unwrap();
    assert_eq!(found.dir(), dir);
    assert_eq!(Unnamed::find(root.path(), "world", &id("1")).err(), Some(crate::CACHE_IN_USE), "one looks at a time");
    let store = AssetStore::open_unnamed(&found).unwrap();
    assert_eq!(store.len(), PAYLOADS);
    let mut bytes = Vec::new();
    store.read_stored(Key::from_content([7; 16]), &mut bytes).unwrap().unwrap();
    assert_eq!(bytes, vec![7; 1000]);
    drop(store);
    found.name(false).unwrap();
    assert_eq!(opens(root.path(), "1"), [Ok(PAYLOADS); 2]);
    assert_eq!(payload(&dir), before);
    // A side folder's name says whose it is; one whose manifests say otherwise is asked too.
    let side = filled(root.path(), "2");
    lose(&side);
    assert!(find(root.path(), "2").is_none());
    write_identity(&side, &id("3")).unwrap();
    assert_eq!(find(root.path(), "2").unwrap().dir(), side);
}

#[test]
fn an_unnamed_store_with_damage_is_read_whole_before_it_is_used() {
    let root = tempfile::tempdir().unwrap();
    let dir = filled(root.path(), "1");
    lose(&dir);
    let mut data = std::fs::read(dir.join("store.data")).unwrap();
    data[2500] ^= 1;
    std::fs::write(dir.join("store.data"), data).unwrap();
    find(root.path(), "1").unwrap().name(true).unwrap();
    assert_eq!(opens(root.path(), "1"), [Err(crate::CACHE_STORE_UNCHECKED), Ok(PAYLOADS - 1)]);
}

#[test]
fn an_interrupted_store_is_looked_into_by_its_checkpoint() {
    let root = tempfile::tempdir().unwrap();
    let dir = filled(root.path(), "1");
    lose(&dir);
    // What a conversion that did not end leaves: no final manifest.
    std::fs::rename(dir.join("store.manifest"), dir.join("store.checkpoint")).unwrap();
    std::fs::remove_file(dir.join("store.manifest.copy")).unwrap();
    let found = find(root.path(), "1").unwrap();
    assert_eq!(AssetStore::open_unnamed(&found).unwrap().len(), PAYLOADS);
}

#[test]
fn a_store_set_aside_waits_for_the_next_removal() {
    let root = tempfile::tempdir().unwrap();
    let dir = filled(root.path(), "1");
    let bytes = generation::size(&dir).unwrap();
    lose(&dir);
    find(root.path(), "1").unwrap().set_aside().unwrap();
    let aside = root.path().join("world.evicted");
    assert!(aside.is_dir() && !dir.exists());
    assert_eq!(opens(root.path(), "1"), [Ok(0); 2], "the next open starts anew");
    assert!(aside.is_dir(), "an open removes nothing");
    // A complete fill's eviction takes it, though it is the only one beside.
    filled(root.path(), "1");
    generation::evict(root.path(), "world", &id("1"), 150).unwrap();
    assert!(!aside.exists());
    assert_eq!(opens(root.path(), "1"), [Ok(PAYLOADS); 2]);
    // One without room asks for it earlier; a second one replaces the first.
    for _ in 0..2 {
        lose(&dir);
        find(root.path(), "1").unwrap().set_aside().unwrap();
        filled(root.path(), "1");
    }
    let freed = crate::remove_set_aside(root.path(), "world").unwrap();
    assert!(freed > 0 && freed < bytes && !aside.exists());
    assert_eq!(crate::remove_set_aside(root.path(), "world"), Ok(0));
    assert_eq!(opens(root.path(), "1"), [Ok(PAYLOADS); 2]);
}

#[cfg(windows)]
#[test]
fn a_manifest_held_for_a_moment_is_waited_for() {
    let root = tempfile::tempdir().unwrap();
    let dir = filled(root.path(), "1");
    let hold = || [harm(&dir.join(FILE), Harm::Held), harm(&dir.join(COPY), Harm::Held)];
    let held = hold();
    let free = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        drop(held);
    });
    wait_for(root.path(), "world", &id("1"), Duration::from_secs(60));
    free.join().unwrap();
    assert_eq!(opens(root.path(), "1"), [Ok(PAYLOADS); 2]);
    let _held = hold();
    wait_for(root.path(), "world", &id("1"), Duration::from_millis(200));
    assert_eq!(opens(root.path(), "1"), [Err(CACHE_IDENTITY_UNREAD); 2], "held longer: the open says so");
}

#[test]
fn adopt_rewrites_an_accepted_identity_and_keeps_the_data() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let kind = prepare_kind(root, "assets", &id("1")).unwrap();
    std::fs::write(kind.join("store.data"), b"payload").unwrap();
    let new = Identity { image_hash: String::new(), ..id("1") };
    let got = adopt_kind(root, "assets", &new, &|_, old| old.producer == "converter" && old.producer_version == "1").unwrap();
    assert_eq!(got, Adopted::From(id("1")));
    // The next open under the new identity keeps every file.
    prepare_kind(root, "assets", &new).unwrap();
    assert_eq!(std::fs::read(kind.join("store.data")).unwrap(), b"payload");
    assert_eq!(adopt_kind(root, "assets", &new, &|_, _| false).unwrap(), Adopted::Current);
}

#[test]
fn adopt_leaves_a_refused_identity_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let kind = prepare_kind(root, "assets", &id("1")).unwrap();
    std::fs::write(kind.join("store.data"), b"payload").unwrap();
    let got = adopt_kind(root, "assets", &id("2"), &|_, old| old.producer_version == "2").unwrap();
    assert_eq!(got, Adopted::Refused(id("1")));
    let text = std::fs::read_to_string(kind.join("cache.toml")).unwrap();
    assert!(text.contains("producer_version = \"1\""), "a refused manifest is not rewritten");
    assert!(kind.join("store.data").exists());
}

#[test]
fn adopt_of_a_missing_or_unreadable_kind_is_absent() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(adopt_kind(dir.path(), "assets", &id("1"), &|_, _| true).unwrap(), Adopted::Absent);
    let kind = prepare_kind(dir.path(), "assets", &id("1")).unwrap();
    for name in [FILE, COPY] {
        std::fs::write(kind.join(name), "garbage = [").unwrap();
    }
    assert_eq!(adopt_kind(dir.path(), "assets", &id("2"), &|_, _| true).unwrap(), Adopted::Absent);
}

#[test]
fn adopt_never_shadows_the_identitys_own_folder() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    prepare_kind(root, "assets", &id("1")).unwrap();
    let own = prepare_kind(root, "assets", &id("2")).unwrap();
    assert_eq!(adopt_kind(root, "assets", &id("2"), &|_, _| true).unwrap(), Adopted::Current);
    assert_eq!(prepare_kind(root, "assets", &id("2")).unwrap(), own);
}

/// A store in a side folder takes the new name with the new identity; the folder
/// of a version that has nothing to pass on stays, whatever its place.
#[test]
fn a_side_folder_is_adopted_under_its_new_name() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    prepare_kind(root, "assets", &id("other")).unwrap();
    let side = prepare_kind(root, "assets", &id("1")).unwrap();
    std::fs::write(side.join("store.data"), b"payload").unwrap();
    let adopts: Adopts<'_> = &|_, have| have.producer_version == "1";
    assert_eq!(adopted_dir(root, "assets", &id("2"), adopts).unwrap(), side, "who only looks finds it before");
    assert_eq!(adopt_kind(root, "assets", &id("2"), adopts).unwrap(), Adopted::From(id("1")));
    let now = root.join(generation::side_name("assets", &id("2")));
    assert!(!side.exists() && std::fs::read(now.join("store.data")).unwrap() == b"payload");
    assert_eq!((prepare_kind(root, "assets", &id("2")).unwrap(), adopted_dir(root, "assets", &id("2"), adopts).unwrap()), (now.clone(), now));
    assert_eq!(adopt_kind(root, "assets", &id("2"), adopts).unwrap(), Adopted::Current);
    // The program before finds no store of its own and starts one beside.
    let back = prepare_kind(root, "assets", &id("1")).unwrap();
    assert!(back == side && !back.join("store.data").exists());
    assert_eq!(read_identity(&root.join("assets")).unwrap(), Some(id("other")));
}

/// Cut anywhere, an adoption is ended by the next one: after the rename of a side
/// folder, and between the two manifests.
#[test]
fn a_cut_adoption_is_ended_by_the_next() {
    let adopts: Adopts<'_> = &|_, have| have.producer_version == "1";
    for side in [false, true] {
        for step in 0..2 {
            let dir = tempfile::tempdir().unwrap();
            let root = dir.path();
            if side {
                prepare_kind(root, "assets", &id("other")).unwrap();
            }
            let mut store = prepare_kind(root, "assets", &id("1")).unwrap();
            std::fs::write(store.join("store.data"), b"payload").unwrap();
            if side {
                let own = root.join(generation::side_name("assets", &id("2")));
                std::fs::rename(&store, &own).unwrap();
                store = own;
            }
            if step == 1 {
                // The copy is written first.
                let first = std::fs::read(store.join(FILE)).unwrap();
                write_identity(&store, &id("2")).unwrap();
                std::fs::write(store.join(FILE), first).unwrap();
            }
            assert_eq!(adopted_dir(root, "assets", &id("2"), adopts).unwrap(), store);
            assert_eq!(adopt_kind(root, "assets", &id("2"), adopts).unwrap(), Adopted::From(id("1")), "side {side}, step {step}");
            let open = prepare_kind(root, "assets", &id("2")).unwrap();
            assert_eq!((std::fs::read(open.join("store.data")).unwrap(), open), (b"payload".to_vec(), store));
        }
    }
}

/// Of several earlier stores the one used last is taken.
#[test]
fn the_last_used_of_the_earlier_stores_is_adopted() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let first = prepare_kind(root, "assets", &id("1")).unwrap();
    let second = prepare_kind(root, "assets", &id("1b")).unwrap();
    assert_eq!(adopt_kind(root, "assets", &id("2"), &|_, _| true).unwrap(), Adopted::From(id("1b")));
    assert!(first.exists() && !second.exists());
}
