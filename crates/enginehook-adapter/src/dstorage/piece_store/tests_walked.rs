//! A walk over a store whose stamp does not count: what is there and fits
//! stays, the rest is computed.

use super::super::facts::tests::{archive as file_with, two};
use super::super::pieces::{KIND_FACTS, facts_key};
use super::*;
use crate::packed_bvh::table;

/// The folder of a store, an archive in it and the pieces of the archive's
/// one resource.
struct Walked {
    dir: tempfile::TempDir,
    archive: Archive,
    pieces: Vec<Located>,
}

impl Walked {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.rpf");
        let (objects, gpu, cuts) = two();
        let pieces = file_with(&path, &objects, &gpu, &cuts);
        Self { dir, archive: Archive { path, relative: "a.rpf".to_owned(), identity: 9 }, pieces }
    }

    fn open(&self) -> AssetStore {
        AssetStore::open_write(self.dir.path(), STORE_KIND, &identity()).unwrap()
    }

    /// What [`look`] finds when the walk finds `packed`.
    fn work(&self, packed: Vec<Vec<Located>>) -> Work {
        let types = FileTypes { offset: 0, cpu: Vec::new(), facts: vec![0x0F] };
        let mut work = Work {
            cache_root: self.dir.path().to_path_buf(),
            store: self.open(),
            types,
            archives: vec![self.archive.clone()],
            stamp: "a stamp".to_owned(),
            new_rule: true,
            spared: Vec::new(),
            missing: false,
            jobs: Vec::new(),
            report: Report::default(),
            new: 0,
            freed: 0,
        };
        plan(&mut work, &self.archive, 0, Vec::new(), packed, Vec::new());
        work
    }

    /// Does the work; how many times it computed resources of an archive.
    fn convert(&self, work: Work) -> (Report, usize) {
        let computed = AtomicUsize::new(0);
        let progress = |_: &str, _: usize, _: usize, done: u64, total: u64| {
            if done > 0 && done == total {
                computed.fetch_add(1, Ordering::Relaxed);
            }
        };
        let report = convert(work, 2, &AtomicBool::new(false), &progress).unwrap();
        assert!(stamp_matches(self.dir.path(), "a stamp"));
        (report, computed.into_inner())
    }

    /// The entry's kind and bytes, and where they are in the data file.
    fn entry(&self) -> (u8, Vec<u8>, PathBuf, u64) {
        let store = self.open();
        let mut bytes = Vec::new();
        let place = store.read_stored(facts_key(9), &mut bytes).unwrap().unwrap();
        (place.kind, bytes, store.data_path(), place.offset)
    }

    /// Puts another entry in its place, whole by its checksum.
    fn replace(&self, kind: u8, entry: Vec<u8>) {
        let store = self.open();
        store.put_replace_wait(self.archive.owner(), facts_key(9), kind, entry.len() as u32, entry).unwrap();
        store.finish().unwrap();
    }
}

#[test]
fn a_walk_computes_nothing_when_the_entry_is_there() {
    let w = Walked::new();
    let packed = || vec![w.pieces.clone(), w.pieces.clone()];
    let first = w.work(packed());
    assert!(!first.is_done(), "no entry");
    let (report, computed) = w.convert(first);
    assert_eq!((report.facts_kept, computed), (0, 1));
    let (kind, bytes, ..) = w.entry();
    assert_eq!(kind, KIND_FACTS);
    // The archive is not there to be read: whatever computed would fail.
    std::fs::remove_file(&w.archive.path).unwrap();
    let again = w.work(packed());
    assert!(again.is_done());
    let (report, computed) = w.convert(again);
    assert_eq!((report.facts_kept, report.facts_resources, report.facts_structures, computed), (1, 2, 2, 0));
    assert_eq!(w.entry().1, bytes);
}

/// An archive that was taken out on purpose is looked at in what was kept of it.
#[test]
fn an_archive_that_is_gone_is_needed_only_when_something_of_it_is_missing() {
    let w = Walked::new();
    let (root, title) = (w.dir.path(), w.dir.path().join("game"));
    std::fs::create_dir(&title).unwrap();
    std::fs::write(title.join("a.rpf"), vec![7; 17 << 20]).unwrap();
    let original = Original::of(&title, &title.join("a.rpf")).unwrap();
    crate::dstorage::rest::tests::keep(root, &title, &original);
    gone::add(root, &original).unwrap();
    let absent = || gone::absent(root, &title, "rpf").unwrap();
    assert!(absent().is_empty(), "it is there still");
    assert_eq!(with_gone(&title, &absent()), archives(&title));
    let there = archives(&title).unwrap();
    std::fs::remove_file(title.join("a.rpf")).unwrap();
    assert_eq!(with_gone(&title, &absent()).unwrap(), there, "the stamp stays the same");
    assert!(absent().len() == 1 && gone::absent(root, &title, "ttpf").unwrap().is_empty());
    let look = |facts: bool| {
        let mut work = w.work(Vec::new());
        work.jobs.clear();
        let at = |work: &mut Work, archive: &Archive, index: usize, file: &Source| {
            let mut index_bytes = [0; 16];
            file.read(0, &mut index_bytes).unwrap();
            assert_eq!((index_bytes, file.size()), ([7; 16], Ok(17 << 20)));
            assert_eq!(file.read(1 << 20, &mut index_bytes), Err(crate::dstorage::rest::NOT_KEPT));
            let packed = if facts { vec![w.pieces.clone()] } else { Vec::new() };
            plan(work, archive, index, Vec::new(), packed, vec![facts_key(9)]);
            Ok(())
        };
        each_archive(&mut work, &there, &absent(), &AtomicBool::new(false), &|_, _, _, _, _| {}, &at).map(|()| work)
    };
    assert_eq!(look(false).err(), Some(gone::NEEDED), "its entry of facts is missing");
    // The conversion made while it was there.
    let store = w.open();
    facts::convert(&store, &std::fs::File::open(&w.archive.path).unwrap(), original.identity, there[0].owner(), &[], 1, &AtomicBool::new(false), &|_, _| {}).unwrap();
    store.put_wait(facts_key(9), KIND_FACTS, 1, vec![1]).unwrap();
    store.finish().unwrap();
    drop(store);
    let mut work = look(false).unwrap();
    assert_eq!(work.jobs.len(), 1, "an old entry goes without the archive");
    work.archives = there.clone();
    convert(work, 1, &AtomicBool::new(false), &|_, _, _, _, _| {}).unwrap();
    assert!(!w.open().contains(facts_key(9)));
    assert!(w.open().contains(facts_key(original.identity)), "what was made of it stays");
    assert_eq!(look(true).err(), Some(gone::NEEDED), "another rule wants facts it does not have");
    for copy in original.copies(root) {
        std::fs::write(copy, b"damaged").unwrap();
    }
    assert_eq!(look(false).err(), Some(gone::NEEDED), "nobody can say what it lacks");
}

#[test]
fn an_archive_without_resources_keeps_its_empty_entry() {
    let w = Walked::new();
    w.convert(w.work(Vec::new()));
    assert!(w.work(Vec::new()).is_done());
    assert!(!w.work(vec![w.pieces.clone()]).is_done(), "an entry of nothing for an archive that has one");
}

#[test]
fn an_entry_that_does_not_fit_is_computed_again() {
    let w = Walked::new();
    let packed = || vec![w.pieces.clone()];
    w.convert(w.work(packed()));
    let good = w.entry().1;
    let resource = facts::resource(&std::fs::File::open(&w.archive.path).unwrap(), &w.pieces, &mut Decompressor::new()).unwrap();
    let encoded = |mut resources: Vec<table::Resource>| table::encode(&mut resources).unwrap();
    assert_eq!(encoded(vec![resource.clone()]), good);
    let behind = table::Resource { start: resource.start + u64::from(resource.len), ..resource.clone() };
    for (what, kind, entry) in [
        ("a resource missing", KIND_FACTS, encoded(Vec::new())),
        ("a resource too many", KIND_FACTS, encoded(vec![resource.clone(), behind.clone()])),
        ("another place", KIND_FACTS, encoded(vec![behind])),
        ("another length", KIND_FACTS, encoded(vec![table::Resource { len: resource.len - 1, ..resource }])),
        ("cut short", KIND_FACTS, good[..good.len() - 16].to_vec()),
        ("another kind", KIND_RAW, good.clone()),
    ] {
        w.replace(kind, entry);
        let work = w.work(packed());
        assert!(!work.is_done(), "{what}");
        let (report, computed) = w.convert(work);
        assert_eq!((report.facts_kept, computed), (0, 1), "{what}");
        assert_eq!((w.entry().0, w.entry().1), (KIND_FACTS, good.clone()), "{what}");
    }
}

#[test]
fn an_entry_whose_bytes_changed_is_computed_again() {
    use std::os::windows::fs::FileExt;
    let w = Walked::new();
    w.convert(w.work(vec![w.pieces.clone()]));
    let (_, good, data, at) = w.entry();
    // A record's word: the entry would still decode and name the resource.
    let file = std::fs::OpenOptions::new().write(true).open(data).unwrap();
    file.seek_write(&[!good[good.len() - 1]], at + good.len() as u64 - 1).unwrap();
    drop(file);
    let work = w.work(vec![w.pieces.clone()]);
    assert!(!work.is_done());
    assert_eq!(w.convert(work).1, 1);
    assert_eq!(w.entry().1, good);
}

/// At its end a conversion removes what no archive asks for any more, and never what
/// was made of an archive that is not there.
#[test]
fn a_finished_conversion_removes_what_no_archive_asks_for() {
    let w = Walked::new();
    let (ours, facts) = (w.archive.owner(), facts_key(9));
    // Its offset is the entry's number.
    let entries = [
        (1, Owner::of("a.rpf", !0), false, "of the archive before it was replaced"),
        (2, ours, false, "not found in the archive"),
        (3, Owner::of("b.rpf", 9), true, "of an archive that is not there"),
        (4, Owner::NONE, false, "of nobody known"),
    ];
    let put = || {
        let store = w.open();
        entries.iter().for_each(|(n, owner, ..)| store.put_replace_wait(*owner, key(1, *n, 4, 4), KIND_RAW, 4, vec![1; 4]).unwrap());
        store.finish().unwrap();
    };
    put();
    w.convert(w.work(vec![w.pieces.clone()]));
    let store = w.open();
    assert!(store.contains(facts) && !store.unowned());
    for (n, _, stays, what) in &entries {
        assert_eq!(store.contains(key(1, *n, 4, 4)), *stays, "{what}");
    }
    drop(store);

    put();
    let mut work = w.work(vec![w.pieces.clone()]);
    work.missing = true;
    w.convert(work);
    assert_eq!([1, 2, 3, 4].map(|n| w.open().contains(key(1, n, 4, 4))), [false, false, true, true], "it may be of the one that is missing");

    let store = w.open();
    store.put_replace_wait(ours, key(1, 2, 4, 4), KIND_RAW, 4, vec![1; 4]).unwrap();
    store.finish().unwrap();
    drop(store);
    let mut work = w.work(vec![w.pieces.clone()]);
    work.spared.push(9);
    w.convert(work);
    assert!(w.open().contains(key(1, 2, 4, 4)), "nobody looked into the archive");
}

/// Every conversion that filled this store names it by its stamp when the
/// store's manifests are lost; another's does not.
#[test]
fn a_store_without_its_manifests_is_known_by_its_stamp() {
    let types = FileTypes { offset: 0, cpu: Vec::new(), facts: Vec::new() };
    let ours = stamp_text("image", &types, &[]);
    for (version, known) in OF_THIS_STORE.into_iter().map(|v| (v, true)).chain([("rpf9-pieces-1", false), ("rpf9-pieces-70", false)]) {
        let dir = tempfile::tempdir().unwrap();
        let store = AssetStore::open_write(dir.path(), STORE_KIND, &identity()).unwrap();
        store.put_wait(facts_key(1), KIND_RAW, 4, vec![1, 2, 3, 4]).unwrap();
        store.finish().unwrap();
        let folder = store.dir().to_owned();
        drop(store);
        for name in ["cache.toml", "cache.toml.copy"] {
            std::fs::remove_file(folder.join(name)).unwrap();
        }
        std::fs::write(folder.join(STAMP), ours.replacen(CONVERTER_VERSION, version, 1)).unwrap();
        adopt_earlier(dir.path()).unwrap();
        let found = AssetStore::open_write(dir.path(), STORE_KIND, &identity()).map(|s| s.len());
        assert_eq!(found, if known { Ok(1) } else { Err(enginehook_cache::CACHE_IDENTITY_LOST) }, "{version}");
        assert_eq!(std::fs::read(folder.join("store.data")).unwrap(), [1, 2, 3, 4]);
    }
}

/// The store of the version before passes to this one as it is, wherever its folder is.
#[test]
fn the_store_of_the_version_before_is_taken_over_whole() {
    let of = |version: &str| enginehook_cache::Identity { producer_version: version.into(), ..identity() };
    for beside in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        if beside {
            AssetStore::open_write(dir.path(), STORE_KIND, &of("rpf9-pieces-1")).unwrap().finish().unwrap();
        }
        let store = AssetStore::open_write(dir.path(), STORE_KIND, &of("rpf9-pieces-2")).unwrap();
        store.put_wait(key(1, 1, 4, 4), KIND_GDEFLATE, 4, vec![1, 2, 3, 4]).unwrap();
        store.finish().unwrap();
        std::fs::write(store.dir().join(STAMP), "of today").unwrap();
        drop(store);
        assert!(!stamp_matches(dir.path(), "of today"));
        adopt_earlier(dir.path()).unwrap();
        assert!(finished(dir.path(), "of today"), "beside {beside}");
        assert!(AssetStore::open_read(dir.path(), STORE_KIND, &identity()).unwrap().contains(key(1, 1, 4, 4)));
        assert_eq!(enginehook_cache::kind_dir(dir.path(), STORE_KIND, &of("rpf9-pieces-1")).unwrap() == dir.path().join(STORE_KIND), beside);
    }
}
