use std::collections::HashMap;
use std::io::{Seek, SeekFrom, Write};

use super::*;
use crate::owner::Owner;
use crate::store::{CHECKPOINT, DATA};
use crate::table::REC;

const COUNT: u32 = 400;
const OLD: u8 = 1;
const NEW: u8 = 2;
/// A kind the pass leaves alone.
const OTHER: u8 = 9;

fn ident() -> Identity {
    Identity { image_hash: "img".into(), producer: "p".into(), producer_version: "1".into() }
}

fn key(n: u32) -> Key {
    Key::new(n, u64::from(n) * 64, 64, 1).unwrap()
}

fn kind(n: u32) -> u8 {
    if n % 10 == 0 { OTHER } else { OLD }
}

fn old(n: u32) -> Vec<u8> {
    vec![n as u8; 700 + (n * 37 % 600) as usize]
}

/// A tenth longer and other bytes, as a store in another codec.
fn turned(stored: &[u8]) -> Vec<u8> {
    vec![!stored[0]; stored.len() + stored.len() / 10]
}

fn owner(n: u32) -> Owner {
    Owner::of(&format!("archive-{}", n % 3), 1)
}

fn pace(steps: Option<usize>, capacity: Option<u64>) -> Pace {
    let capacity = capacity.map(|c| c + 3 * u64::from(COUNT) * REC as u64);
    Pace { chunk: 3000, checkpoint: 16 << 10, worth: 4 << 10, range: 600, steps, capacity }
}

fn first_store(root: &Path) -> u64 {
    let s = AssetStore::open_write(root, "pieces", &ident()).unwrap();
    for n in 0..COUNT {
        s.put_replace_wait(owner(n), key(n), kind(n), 7, old(n)).unwrap();
    }
    s.finish().unwrap();
    len(root)
}

fn len(root: &Path) -> u64 {
    std::fs::metadata(root.join("pieces").join(DATA)).unwrap().len()
}

/// Spoils the stored bytes of `n`.
fn spoil(root: &Path, n: u32) {
    let at = AssetStore::open_read(root, "pieces", &ident()).unwrap().get(key(n)).unwrap().offset;
    let mut file = std::fs::OpenOptions::new().write(true).open(root.join("pieces").join(DATA)).unwrap();
    file.seek(SeekFrom::Start(at + 5)).unwrap();
    file.write_all(b"spoiled").unwrap();
}

#[derive(Default)]
struct Seen {
    stop: AtomicBool,
    damaged: AtomicUsize,
    turned: AtomicUsize,
    last: Mutex<(u64, u64)>,
}

/// One pass; it is asked to stop after `most` entries.
fn pass(root: &Path, seen: &Seen, most: usize, pace: Pace) -> Result<Rewritten, Refusal> {
    let progress = |done: u64, of: u64| {
        let mut last = seen.last.lock();
        *last = (last.0.max(done), of);
    };
    let damaged = || {
        seen.damaged.fetch_add(1, Ordering::Relaxed);
        Ok(())
    };
    let how = Rewrite { wanted: &|kind| kind == OLD, percent: 110, threads: 3, stop: &seen.stop, progress: &progress, worker: &|| {}, damaged: &damaged };
    let turn = || {
        Ok(|place: Place, stored: &[u8]| {
            assert_eq!((place.kind, place.raw_len), (OLD, 7));
            if seen.turned.fetch_add(1, Ordering::Relaxed) + 1 >= most {
                seen.stop.store(true, Ordering::Relaxed);
            }
            // The writer keeps up: its places do not depend on timing.
            std::thread::sleep(std::time::Duration::from_micros(50));
            Ok((NEW, turned(stored)))
        })
    };
    AssetStore::rewrite_at(root, "pieces", &ident(), &how, turn, &|_| {}, pace)
}

/// How many entries are turned. Play opens the store; each payload is whole, for the
/// original it was made of, and only `gone` are missing.
fn check(root: &Path, gone: &[u32]) -> usize {
    let owners = AssetStore::open_inspect(&root.join("pieces")).unwrap();
    let owners: HashMap<Key, Owner> = owners.entries().unwrap().map(|(key, e)| (key, e.owner)).collect();
    let s = AssetStore::open_read(root, "pieces", &ident()).unwrap();
    let mut out = Vec::new();
    let mut new = 0;
    for n in 0..COUNT {
        let found = s.read_stored(key(n), &mut out).unwrap();
        assert_eq!(found.is_none(), gone.contains(&n), "key {n}");
        let Some(e) = found else { continue };
        assert_eq!((e.raw_len, owners[&key(n)]), (7, owner(n)), "key {n}");
        new += usize::from(e.kind == NEW);
        match e.kind {
            NEW => assert_eq!(out, turned(&old(n)), "key {n}"),
            kept => assert!(kept == kind(n) && out == old(n), "key {n}"),
        }
    }
    assert!(!root.join("pieces").join(CHECKPOINT).exists());
    new
}

fn all() -> usize {
    (0..COUNT).filter(|&n| kind(n) == OLD).count()
}

#[test]
fn every_entry_of_the_kinds_is_turned_in_place() {
    let dir = tempfile::tempdir().unwrap();
    let before = first_store(dir.path());
    let seen = Seen::default();
    let done = pass(dir.path(), &seen, usize::MAX, pace(None, None)).unwrap();
    assert_eq!((done.entries, done.damaged, done.ended, done.no_room), (all() as u64, 0, None, None));
    assert!(done.after > done.before && done.raw == 7 * done.entries);
    assert_eq!(*seen.last.lock(), (done.raw, done.raw));
    assert_eq!(check(dir.path(), &[]), all());
    let grown = len(dir.path()) - before;
    assert!(grown < done.after / 2, "grown by {grown} of {}", done.after);
    // Nothing is left to do, and nothing is written for it.
    let manifest = || std::fs::metadata(dir.path().join("pieces").join("store.manifest")).unwrap().modified().unwrap();
    let at = manifest();
    assert_eq!(pass(dir.path(), &Seen::default(), usize::MAX, pace(None, None)).unwrap(), Rewritten::default());
    assert_eq!(manifest(), at);
}

#[test]
fn a_stopped_pass_leaves_a_store_for_play_and_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    first_store(dir.path());
    let mut turned = 0;
    for most in [1, 50, 120] {
        let done = pass(dir.path(), &Seen::default(), most, pace(None, None)).unwrap();
        assert_eq!(done.ended, Some(REWRITE_STOPPED));
        assert!((most as u64..most as u64 + 3).contains(&done.entries), "{} of {most}", done.entries);
        turned += done.entries as usize;
        assert_eq!(check(dir.path(), &[]), turned);
    }
    let done = pass(dir.path(), &Seen::default(), usize::MAX, pace(None, None)).unwrap();
    assert_eq!((done.entries as usize, done.ended), (all() - turned, None));
    assert_eq!(check(dir.path(), &[]), all());
}

#[test]
fn a_disk_that_fills_up_on_the_way_leaves_a_store_for_play() {
    let dir = tempfile::tempdir().unwrap();
    let before = first_store(dir.path());
    let done = pass(dir.path(), &Seen::default(), usize::MAX, pace(None, Some(before + 9000))).unwrap();
    assert_eq!(done.ended, Some(CACHE_DISK_FULL));
    let kept = check(dir.path(), &[]);
    assert!(kept < all(), "{kept}");
    // Room was made: it goes on with what is left.
    let seen = Seen::default();
    assert_eq!(pass(dir.path(), &seen, usize::MAX, pace(None, None)).unwrap().ended, None);
    assert_eq!(seen.turned.into_inner(), all() - kept);
    assert_eq!(check(dir.path(), &[]), all());
}

/// Every step of the writer fails in turn, its last write torn. Either the pass ends
/// with a store for play, or the next one finds every payload and ends it. Most of the
/// time is the disk's: many stores at once.
#[test]
fn a_write_that_fails_at_any_step_loses_no_payload() {
    let (next, whole, last) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(usize::MAX));
    let one = |steps: usize| {
        let dir = tempfile::tempdir().unwrap();
        first_store(dir.path());
        let first = pass(dir.path(), &Seen::default(), usize::MAX, pace(Some(steps), None));
        if first.is_ok() {
            check(dir.path(), &[]);
            whole.fetch_add(1, Ordering::Relaxed);
        }
        let seen = Seen::default();
        assert_eq!(pass(dir.path(), &seen, usize::MAX, pace(None, None)).unwrap().ended, None, "step {steps}");
        assert_eq!((check(dir.path(), &[]), seen.damaged.into_inner()), (all(), 0), "step {steps}");
        if first.is_ok_and(|done| done.ended.is_none()) {
            last.fetch_min(steps, Ordering::Relaxed);
        }
    };
    let work = || loop {
        let steps = next.fetch_add(1, Ordering::Relaxed);
        if steps >= last.load(Ordering::Relaxed) {
            return;
        }
        assert!(steps < 5000, "no pass came to its end");
        one(steps);
    };
    std::thread::scope(|scope| (0..16).for_each(|_| _ = scope.spawn(work)));
    let (steps, whole) = (last.into_inner(), whole.into_inner());
    assert!(steps > 20 && whole > 5, "{steps} steps, {whole}");
}

#[test]
fn a_damaged_entry_leaves_the_store_after_the_caller_is_told() {
    let dir = tempfile::tempdir().unwrap();
    first_store(dir.path());
    spoil(dir.path(), 11);
    spoil(dir.path(), 222);
    let seen = Seen::default();
    let done = pass(dir.path(), &seen, usize::MAX, pace(None, None)).unwrap();
    assert_eq!((done.entries as usize, done.damaged, done.ended), (all() - 2, 2, None));
    assert_eq!(seen.damaged.into_inner(), 1);
    assert_eq!(check(dir.path(), &[11, 222]), all() - 2);
}

/// A caller that cannot be told, or a worker that fails, stops the pass: nothing leaves
/// the store.
#[test]
fn a_refusal_stops_the_pass_and_keeps_every_entry() {
    const NO: Refusal = Refusal::new("test-no");
    let dir = tempfile::tempdir().unwrap();
    first_store(dir.path());
    let stop = AtomicBool::new(false);
    let how = Rewrite { wanted: &|kind| kind == OLD, percent: 110, threads: 2, stop: &stop, progress: &|_, _| {}, worker: &|| {}, damaged: &|| Err(NO) };
    let run = |turn: fn(Place, &[u8]) -> Result<(u8, Vec<u8>), Refusal>| AssetStore::rewrite_at(dir.path(), "pieces", &ident(), &how, || Ok(turn), &|_| {}, pace(None, None)).unwrap().ended;
    assert_eq!(run(|_, _| Err(CACHE_IO)), Some(CACHE_IO));
    assert_eq!(run(|_, _| panic!("a bug")), Some(PANICKED));
    assert_eq!(check(dir.path(), &[]), 0);
    // Every wanted entry is damaged: whichever comes first, nobody could be told.
    let entries = AssetStore::open_inspect(&dir.path().join("pieces")).unwrap().len();
    (0..COUNT).filter(|&n| kind(n) == OLD).for_each(|n| spoil(dir.path(), n));
    assert_eq!(run(|_, _| unreachable!()), Some(NO));
    assert_eq!(AssetStore::open_inspect(&dir.path().join("pieces")).unwrap().len(), entries);
}

#[test]
fn too_little_room_is_told_before_the_first_write() {
    let dir = tempfile::tempdir().unwrap();
    let before = first_store(dir.path());
    let stop = AtomicBool::new(false);
    // No volume has room for this.
    let how = Rewrite { wanted: &|kind| kind == OLD, percent: 1 << 40, threads: 1, stop: &stop, progress: &|_, _| {}, worker: &|| {}, damaged: &|| Ok(()) };
    let done = AssetStore::rewrite(dir.path(), "pieces", &ident(), &how, || Ok(|_: Place, _: &[u8]| -> Result<(u8, Vec<u8>), Refusal> { unreachable!() }), &|_| {}).unwrap();
    assert_eq!((done.entries, done.ended), (0, Some(CACHE_DISK_FULL)));
    assert!(done.no_room.is_some_and(|(free, needs)| free < needs));
    assert_eq!((check(dir.path(), &[]), len(dir.path())), (0, before));
}

#[test]
fn a_tally_counts_the_kinds_asked_for_in_a_store_left_open_too() {
    let dir = tempfile::tempdir().unwrap();
    first_store(dir.path());
    let tally = AssetStore::tally(&dir.path().join("pieces"), &|kind| kind == OLD).unwrap();
    let stored = (0..COUNT).filter(|&n| kind(n) == OLD).map(|n| old(n).len() as u64).sum();
    assert_eq!(tally, Tally { entries: all() as u64, stored, raw: 7 * all() as u64, all: u64::from(COUNT), stamped: true });
    assert_eq!(tally.grows(110), stored / 100 * 110 - stored);
    assert_eq!(Tally::default().needs(110), 0);
    // A session that died: the final manifest is gone, a checkpoint is there.
    let s = AssetStore::open_write_at(dir.path(), "pieces", &ident(), &|_| {}, pace(None, None)).unwrap();
    for n in (0..COUNT).filter(|&n| kind(n) == OLD).take(100) {
        s.put_replace_wait(owner(n), key(n), NEW, 7, turned(&old(n))).unwrap();
    }
    drop(s);
    let folder = dir.path().join("pieces");
    std::fs::remove_file(folder.join(MANIFEST_COPY)).unwrap_or_default();
    std::fs::remove_file(folder.join(MANIFEST)).unwrap_or_default();
    assert_eq!(AssetStore::tally(&folder, &|kind| kind == OLD).unwrap().entries as usize, all() - 100);
    assert_eq!(AssetStore::tally(&dir.path().join("none"), &|_| true).unwrap(), Tally::default());
}
