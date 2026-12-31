use super::*;
use enginehook_cache::{AssetStore, Identity, Key};

fn id() -> Identity {
    Identity { image_hash: String::new(), producer: "converter".into(), producer_version: "1".into() }
}

/// A store of one payload whose manifests are lost.
fn unnamed() -> (tempfile::TempDir, Unnamed) {
    let root = tempfile::tempdir().unwrap();
    let store = AssetStore::open_write(root.path(), "world", &id()).unwrap();
    store.put_wait(Key::from_content([1; 16]), 1, 4, vec![1; 4]).unwrap();
    store.finish().unwrap();
    for name in ["cache.toml", "cache.toml.copy"] {
        std::fs::remove_file(store.dir().join(name)).unwrap();
    }
    drop(store);
    let found = Unnamed::find(root.path(), "world", &id()).unwrap().unwrap();
    (root, found)
}

#[test]
fn the_places_are_spread_from_the_first_to_the_last() {
    let places = |len, most| spread(len, most).collect::<Vec<_>>();
    assert_eq!(places(0, 4), []);
    assert_eq!(places(1, 4), [0]);
    assert_eq!(places(3, 4), [0, 1, 2]);
    assert_eq!(places(10, 4), [0, 3, 6, 9]);
    assert_eq!(places(10, 1), [0]);
    let many = places(1_000_003, SAMPLE);
    assert!(many.len() == SAMPLE && many.windows(2).all(|two| two[0] < two[1]) && many[SAMPLE - 1] == 1_000_002);
}

#[test]
fn only_equal_entries_keep_a_store_and_only_a_whole_game_gives_it_up() {
    let missing = ["levels.rpf".to_owned()];
    let same = Sample { same: 3, ..Sample::default() };
    let other = Some("another kind");
    for (sample, missing, wanted) in [
        (same, &[][..], Ok(Settled::Ours)),
        (same, &missing[..], Ok(Settled::Ours)),
        (Sample { damaged: 2, ..same }, &[], Ok(Settled::Ours)),
        (Sample { unpacked_not: 2, ..same }, &[], Ok(Settled::Ours)),
        (Sample { other, ..same }, &[], Ok(Settled::Again)),
        (Sample::default(), &[], Ok(Settled::Again)),
        (Sample { damaged: 2, ..Sample::default() }, &[], Ok(Settled::Again)),
        (Sample { other, unpacked_not: 1, ..same }, &[], Ok(Settled::Again)),
        (Sample { other, ..same }, &missing, Err(ORIGINALS_MISSING)),
        (Sample::default(), &missing, Err(ORIGINALS_MISSING)),
        (Sample { unpacked_not: 1, ..Sample::default() }, &[], Err(ORIGINALS_DAMAGED)),
    ] {
        let (root, found) = unnamed();
        assert_eq!(end(found, &sample, missing), wanted, "{sample:?}");
        let opened = AssetStore::open_write(root.path(), "world", &id()).map(|store| store.len());
        let aside = root.path().join("world.evicted").is_dir();
        let expected = match wanted {
            Ok(Settled::Ours) => (Ok(1), false),
            Ok(_) => (Ok(0), true),
            Err(_) => (Err(enginehook_cache::CACHE_IDENTITY_LOST), false),
        };
        assert_eq!((opened, aside), expected, "{sample:?}");
    }
}
