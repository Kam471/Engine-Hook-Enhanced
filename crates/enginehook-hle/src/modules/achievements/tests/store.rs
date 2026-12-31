use super::super::store::{Entries, FILE, Fault, Progress, Store, Unlock, read};
use super::{NUMBERS, NOW, TITLE};

fn folder() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(FILE);
    (dir, path)
}

fn open(path: &std::path::Path) -> Store {
    Store::open(path, TITLE, NUMBERS, NOW).unwrap()
}

/// A report of what the player does now.
fn now(store: &mut Store, reported: &[(u32, u8)], at: u64) -> std::io::Result<Vec<u32>> {
    store.report(reported, |_| false, at).map(|unlocked| unlocked.into_iter().map(|u| u.id).collect())
}

fn done(found: bool) -> Progress {
    Progress { percent: 100, unlocked: Some(NOW), found }
}

fn names(dir: &std::path::Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

#[test]
fn a_missing_file_holds_nothing_and_opening_writes_none() {
    let (dir, path) = folder();
    assert_eq!(read(&path, Some(TITLE), NUMBERS).unwrap(), Default::default());
    assert!(open(&path).entries().is_empty());
    assert!(names(dir.path()).is_empty());
}

#[test]
fn progress_and_unlocks_survive_a_new_start() {
    let (dir, path) = folder();
    let mut store = open(&path);
    assert_eq!(now(&mut store, &[(12, 40), (7, 100)], NOW).unwrap(), [7]);
    drop(store);
    assert_eq!(names(dir.path()), [FILE], "no temporary file stays");
    let kept = Entries::from([(7, done(false)), (12, Progress { percent: 40, unlocked: None, found: false })]);
    assert_eq!(*open(&path).entries(), kept);
    let reading = read(&path, Some(TITLE), NUMBERS).unwrap();
    assert_eq!((reading.entries, reading.damaged), (kept, None));
}

#[test]
fn a_repeated_unlock_keeps_the_first_time_and_a_percent_only_rises() {
    let (_dir, path) = folder();
    let mut store = open(&path);
    assert_eq!(now(&mut store, &[(7, 100)], NOW).unwrap(), [7]);
    let written = std::fs::metadata(&path).unwrap().modified().unwrap();
    assert!(now(&mut store, &[(7, 100)], NOW + 50).unwrap().is_empty());
    assert!(now(&mut store, &[(7, 30)], NOW + 50).unwrap().is_empty());
    assert!(now(&mut store, &[(8, 0)], NOW + 50).unwrap().is_empty());
    assert_eq!(std::fs::metadata(&path).unwrap().modified().unwrap(), written, "nothing changed: nothing is written");
    assert_eq!(*store.entries(), Entries::from([(7, done(false))]));
    now(&mut store, &[(9, 60)], NOW).unwrap();
    now(&mut store, &[(9, 20)], NOW).unwrap();
    assert_eq!(store.entries()[&9].percent, 60);
    assert_eq!(now(&mut store, &[(9, 100), (9, 100)], NOW).unwrap(), [9], "twice in one report is one unlock");
}

#[test]
fn a_damaged_file_is_kept_aside_and_its_good_lines_go_on() {
    for (bad, line, kept) in [
        ("enginehook-achievements 1 0123ABCD\n7 100 1798639680\n12 4", 3, 1),
        ("enginehook-achievements 1 0123ABCD\n7 100 1798639680\n", 2, 1),
        ("enginehook-achievements 1 0123ABCD\n7 100 1798639680\n12 40 -\nend 1\n", 4, 2),
        ("enginehook-achievements 1 0123ABCD\n7 100 1798639680\n7 40 -\nend 1\n", 3, 1),
        ("enginehook-achievements 1 0123ABCD\n55 100 1798639680\n0 10 -\n5 101 -\n6 100 -\n8 10 5\n4 10 -\nend 1\n", 2, 1),
        // Form 2: an unlock says where, and nothing else does.
        ("enginehook-achievements 2 0123ABCD\n7 100 1798639680 save\n8 100 1798639680\nend 1\n", 3, 1),
        ("enginehook-achievements 2 0123ABCD\n7 100 1798639680 game\n8 100 1798639680 dream\n9 40 - save\nend 1\n", 3, 1),
        ("enginehook-achievements 1 0123ABCD\n7 100 1798639680\n8 100 1798639680 save\nend 1\n", 3, 1),
        ("\0\0\0\0\0\0", 1, 0),
        ("", 1, 0),
        ("something else", 1, 0),
    ] {
        let (dir, path) = folder();
        std::fs::write(&path, bad).unwrap();
        let reading = read(&path, Some(TITLE), NUMBERS).unwrap();
        assert_eq!((reading.damaged, reading.entries.len()), (Some(line), kept), "{bad:?}");
        assert_eq!(std::fs::read(&path).unwrap(), bad.as_bytes(), "reading changes nothing");
        assert_eq!(open(&path).entries().len(), kept);
        let names = names(dir.path());
        assert_eq!(names, ["enginehook-achievements.damaged-20261230-140800.txt", FILE]);
        assert_eq!(std::fs::read(dir.path().join(&names[0])).unwrap(), bad.as_bytes());
        assert_eq!(read(&path, Some(TITLE), NUMBERS).unwrap().damaged, None);
    }
}

#[test]
fn a_file_of_a_later_form_or_another_title_is_left_alone() {
    for (text, name) in [("enginehook-achievements 3 0123ABCD more\n", "achievements-file-form"), ("enginehook-achievements 1 89ABCDEF\nend 0\n", "achievements-file-title")] {
        let (dir, path) = folder();
        std::fs::write(&path, text).unwrap();
        let refused: Fault = Store::open(&path, TITLE, NUMBERS, NOW).err().unwrap();
        assert_eq!(refused.name(), name);
        assert_eq!((names(dir.path()), std::fs::read_to_string(&path).unwrap()), (vec![FILE.to_owned()], text.to_owned()));
    }
}

#[test]
fn what_is_not_on_the_disk_is_not_unlocked() {
    let (dir, path) = folder();
    let mut store = open(&path);
    // A folder takes the file's name: the write fails.
    std::fs::create_dir(&path).unwrap();
    assert!(now(&mut store, &[(7, 100)], NOW).is_err());
    assert!(store.entries().is_empty());
    assert!(matches!(Store::open(&path, TITLE, NUMBERS, NOW), Err(Fault::Disk(_))));
    std::fs::remove_dir(&path).unwrap();
    assert_eq!(now(&mut store, &[(7, 100)], NOW).unwrap(), [7]);
    drop(dir);
}

#[test]
fn what_an_earlier_version_wrote_since_is_taken_over_and_no_unlock_is_lost() {
    let (dir, loose) = folder();
    let path = dir.path().join("saves").join(FILE);
    std::fs::create_dir(path.parent().unwrap()).unwrap();
    let mut store = open(&path);
    assert!(!store.take_over(&loose, NOW).unwrap(), "there is none");
    now(&mut store, &[(1, 100), (2, 100), (3, 60), (4, 20), (5, 100)], NOW).unwrap();
    // Cut off in the last line: the good ones count.
    let old = format!("enginehook-achievements 1 0123ABCD\n1 100 {}\n2 100 {}\n3 30 -\n4 100 {NOW}\n5 70 -\n6 100 {NOW}\n7 1", NOW - 9, NOW + 9);
    std::fs::write(&loose, &old).unwrap();
    assert!(store.take_over(&loose, NOW).unwrap());
    let done = |unlocked| Progress { percent: 100, unlocked: Some(unlocked), found: false };
    let all = Entries::from([(1, done(NOW - 9)), (2, done(NOW)), (3, Progress { percent: 60, unlocked: None, found: false }), (4, done(NOW)), (5, done(NOW)), (6, done(NOW))]);
    assert_eq!(*store.entries(), all);
    assert_eq!(*open(&path).entries(), all);
    // The old file is kept, out of the way of the next start.
    assert_eq!(names(dir.path()), ["saves"]);
    assert_eq!(names(path.parent().unwrap()), ["enginehook-achievements.earlier-20261230-140800.txt", FILE]);
    assert_eq!(std::fs::read_to_string(path.with_file_name("enginehook-achievements.earlier-20261230-140800.txt")).unwrap(), old);
    // One of another title says nothing of this one, and stays.
    std::fs::write(&loose, "enginehook-achievements 1 89ABCDEF\n8 100 5\nend 1\n").unwrap();
    assert_eq!(store.take_over(&loose, NOW).unwrap_err().name(), "achievements-file-title");
    assert!(loose.exists() && *store.entries() == all);
}

#[test]
fn an_unlock_keeps_whether_the_save_had_it() {
    let (_dir, path) = folder();
    let mut store = open(&path);
    let report = |store: &mut Store, reported: &[(u32, u8)], found: bool| store.report(reported, |_| found, NOW).unwrap();
    assert_eq!(report(&mut store, &[(1, 100), (2, 100), (13, 54)], true), [Unlock { id: 1, found: true }, Unlock { id: 2, found: true }]);
    assert!(!store.entries()[&13].found, "only what is unlocked was found");
    assert_eq!(report(&mut store, &[(13, 100)], false), [Unlock { id: 13, found: false }]);
    // At the next start the title reports all of them again, from the save.
    assert!(report(&mut store, &[(1, 100), (13, 100)], true).is_empty());
    let kept = Entries::from([(1, done(true)), (2, done(true)), (13, done(false))]);
    assert_eq!(*store.entries(), kept);
    assert_eq!(*open(&path).entries(), kept);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), format!("enginehook-achievements 2 0123ABCD\n1 100 {NOW} save\n2 100 {NOW} save\n13 100 {NOW} game\nend 3\n"));
}

#[test]
fn the_one_for_all_the_others_came_the_way_they_did() {
    let last = |found_all: bool| {
        let (_dir, path) = folder();
        let mut store = open(&path);
        store.report(&[(1, 100), (54, 100)], |id| found_all || id == 1, NOW).unwrap();
        // The title reports it by itself: nothing else is known of it.
        store.report(&[(NUMBERS.last, 100)], |_| panic!("not asked"), NOW).unwrap()
    };
    assert_eq!(last(true), [Unlock { id: 1000, found: true }]);
    assert_eq!(last(false), [Unlock { id: 1000, found: false }]);
}

#[test]
fn a_file_of_the_first_form_is_read_and_goes_on_in_the_second() {
    let (dir, path) = folder();
    let old = format!("enginehook-achievements 1 0123ABCD\n7 100 {NOW}\n12 40 -\nend 2\n");
    std::fs::write(&path, &old).unwrap();
    let mut store = open(&path);
    assert_eq!(store.entries()[&7], done(false));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), old, "opening changes nothing");
    now(&mut store, &[(12, 41)], NOW).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), format!("enginehook-achievements 2 0123ABCD\n7 100 {NOW} game\n12 41 -\nend 2\n"));
    assert_eq!(names(dir.path()), [FILE]);
}
