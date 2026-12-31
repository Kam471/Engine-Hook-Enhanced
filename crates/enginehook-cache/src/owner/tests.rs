use super::*;
use crate::{AssetStore, Compaction, Identity, Key};

#[test]
fn an_owner_is_one_path_and_one_identity_and_fits_a_record() {
    let owner = Owner::of("data\\levels.rpf", 0x1234_5678_9ABC_DEF0);
    assert_eq!(owner, Owner::of("/Data/LEVELS.rpf", 0x1234_5678_9ABC_DEF0));
    let (newer, other) = (Owner::of("data\\levels.rpf", !0), Owner::of("data\\packs.rpf", 0x1234_5678_9ABC_DEF0));
    assert!(newer != owner && newer.path() == owner.path());
    assert!(other != owner && other.path() != owner.path());
    for owner in [owner, newer, other, owner.listed(), newer.listed(), Owner::LOST, Owner::NONE] {
        assert_eq!(Owner::from_bytes(&owner.bytes()), owner);
    }
    assert_eq!((owner.listed().path(), owner.listed() == owner), (owner.path(), false));
}

#[test]
fn only_what_no_original_asks_for_goes() {
    let of = |path: &str, identity: u64| Owner::of(path, identity << 40);
    let (walked, spared, gone) = (of("walked", 1), of("spared", 1), of("gone", 1));
    let originals = |all: bool, missing| Originals::new([(walked, true), (spared, all)], missing);
    for (what, owner, all, missing, stays) in [
        ("not found in an original that was gone through", walked, false, false, None),
        ("the same, asked for by play", walked.listed(), false, false, Some(walked.listed())),
        ("of one that was not gone through", spared, false, false, Some(spared)),
        ("of one that was replaced", of("spared", 2), false, false, None),
        ("the same, asked for by play", of("walked", 2).listed(), false, false, None),
        ("of one that is not there", gone, true, true, Some(gone)),
        ("the same, asked for by play", gone.listed(), true, true, Some(gone.listed())),
        ("of nobody known, not all gone through", Owner::NONE, false, false, Some(Owner::NONE)),
        ("of nobody known, one missing", Owner::NONE, true, true, Some(Owner::LOST)),
        ("of nobody known, all there", Owner::NONE, true, false, None),
        ("kept because one was missing", Owner::LOST, true, false, Some(Owner::LOST)),
    ] {
        assert_eq!(originals(all, missing).unclaimed(owner), stays, "{what}");
    }
}

fn id() -> Identity {
    Identity { image_hash: String::new(), producer: "converter".into(), producer_version: "1".into() }
}

fn key(n: u8) -> Key {
    Key::from_content([n; 16])
}

/// The keys the finished store holds, with their owners, and what play reads.
fn held(root: &std::path::Path) -> Vec<(u8, Owner)> {
    let dir = crate::kind_dir(root, "world", &id()).unwrap();
    let entries: Vec<_> = AssetStore::open_inspect(&dir).unwrap().entries().unwrap().collect();
    let play = AssetStore::open_read(root, "world", &id()).unwrap();
    let mut bytes = Vec::new();
    let mut all: Vec<(u8, Owner)> = (0..8)
        .filter_map(|n| {
            let (_, entry) = entries.iter().find(|(k, _)| *k == key(n))?;
            assert!(play.read_stored(key(n), &mut bytes).unwrap().is_some() && bytes[..] == [n; 100]);
            Some((n, entry.owner))
        })
        .collect();
    assert_eq!(all.len(), entries.len());
    all.sort_by_key(|(n, _)| *n);
    all
}

/// A store an earlier program wrote: its first whole conversion says whose each entry
/// is and removes the others; a changed original then takes only its own along.
#[test]
fn a_store_learns_its_owners_and_loses_what_nobody_asks_for() {
    let root = tempfile::tempdir().unwrap();
    let (a, b) = (Owner::of("a.rpf", 1 << 40), Owner::of("b.rpf", 1 << 40));
    let open = || AssetStore::open_write(root.path(), "world", &id()).unwrap();
    let store = open();
    (0..6).for_each(|n| store.put_wait(key(n), 1, 100, vec![n; 100]).unwrap());
    store.finish().unwrap();
    drop(store);

    // One that was cut says what it met, and removes nothing.
    let store = open();
    assert!(store.unowned());
    store.claim(key(0), a);
    store.finish().unwrap();
    drop(store);
    assert_eq!(held(root.path())[..2], [(0, a), (1, Owner::NONE)]);

    let store = open();
    assert!(store.unowned());
    [0, 1, 2].iter().for_each(|n| store.claim(key(*n), a));
    store.claim(key(3), b);
    store.claim(key(3), a);
    store.claim(key(7), a);
    store.put_replace_wait(b, key(6), 1, 100, vec![6; 100]).unwrap();
    assert_eq!(store.sweep(&Originals::new([(a, true), (b, true)], false)), Ok(Swept { entries: 2, bytes: 200 }));
    store.finish().unwrap();
    drop(store);
    let all = [(0, a), (1, a), (2, a), (3, b), (6, b)];
    assert_eq!(held(root.path()), all);

    // The compaction moves payloads and changes no owner.
    let now = Compaction { min_permille: 0, min_bytes: 1 };
    AssetStore::compact(root.path(), "world", &id(), &now, &std::sync::atomic::AtomicBool::new(false), &|_, _| {}).unwrap();
    assert_eq!(held(root.path()), all);

    let store = open();
    assert!(!store.unowned());
    let newer = Owner::of("a.rpf", 2 << 40);
    store.put_replace_wait(newer, key(4), 1, 100, vec![4; 100]).unwrap();
    assert_eq!(store.sweep(&Originals::new([(newer, true), (b, false)], false)), Ok(Swept { entries: 3, bytes: 300 }));
    store.finish().unwrap();
    drop(store);
    assert_eq!(held(root.path()), [(3, b), (4, newer), (6, b)]);
}
