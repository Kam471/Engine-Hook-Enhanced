use super::*;

const SECOND: u64 = 10_000_000;

/// Looks two seconds apart on a PC with 16 processors: `ours` and `pc`
/// processors in use, and the parts of its time each drive was busy.
fn load(ours: f64, pc: f64, drives: &[Option<u64>], usable: usize, held: Option<usize>) -> Load {
    let at = Instant::now();
    let counters = |busy: Option<u64>, end: bool| {
        busy.map(|busy| if end { DriveCounters { read: 4 << 30, written: 2 << 20, idle: (100 - busy) * SECOND / 50, asked: 7 + 2 * SECOND } } else { DriveCounters { read: 0, written: 0, idle: 0, asked: 7 } })
    };
    let from = Look { at, ours: 5, idle: 0, all: 0, drives: drives.iter().map(|busy| counters(*busy, false)).collect() };
    let used = |n: f64| (n * 2.0 * SECOND as f64) as u64;
    let to = Look { at: at + Duration::from_secs(2), ours: 5 + used(ours), idle: used(16.0 - pc), all: used(16.0), drives: drives.iter().map(|busy| counters(*busy, true)).collect() };
    let letters: Vec<_> = ['C', 'D', 'E'].into_iter().map(Some).take(drives.len()).collect();
    between(&from, &to, &letters, usable, held).unwrap()
}

#[test]
fn what_holds_it_back_is_told_from_the_measures() {
    let limit = |ours, pc, disk, held| load(ours, pc, &[disk], 16, held).limit;
    assert_eq!(limit(15.0, 15.5, Some(100), None), Limit::Processor, "threads that all compute do not wait for the disk");
    assert_eq!(limit(4.0, 5.0, Some(97), None), Limit::Disk);
    assert_eq!(limit(4.0, 16.0, Some(30), None), Limit::Programs);
    assert_eq!(limit(4.0, 5.0, Some(30), Some(3)), Limit::Memory(3));
    assert_eq!(limit(10.0, 11.0, Some(60), None), Limit::Both);
    assert_eq!(limit(1.0, 2.0, Some(30), None), Limit::Other);
    assert_eq!(limit(1.0, 2.0, None, None), Limit::Other, "a disk that says nothing is not blamed");
}

#[test]
fn a_smaller_share_of_the_processors_is_the_measure() {
    let load = load(3.8, 4.2, &[Some(20)], 4, None);
    assert_eq!((load.used, load.usable, load.limit), (38, 4, Limit::Processor));
}

#[test]
fn the_busiest_drive_is_shown_with_what_it_moves() {
    let shown = load(2.0, 3.0, &[Some(10), Some(90), None], 16, None);
    assert_eq!(shown.disk, Some(Disk { letter: Some('D'), busy: 90, read: 2 << 30, written: 1 << 20 }));
    assert_eq!(shown.limit, Limit::Disk);
    assert_eq!(load(2.0, 3.0, &[None], 16, None).disk, None);
}

#[test]
fn two_looks_at_one_moment_say_nothing() {
    let look = Look { at: Instant::now(), ours: 1, idle: 1, all: 1, drives: Vec::new() };
    assert_eq!(between(&look, &look, &[], 16, None), None);
}

/// This PC's own counters: they are there, they grow, and they stay in bounds.
#[test]
fn the_counters_of_this_pc_are_read() {
    let folder = tempfile::tempdir().unwrap();
    let drive = Drive::of(folder.path()).expect("the test's folder is on a drive");
    assert!(drive.letter.is_some_and(|letter| letter.is_ascii_uppercase()));
    let drives = [drive];
    let from = counters::look(&drives).unwrap();
    let mut n = 0u64;
    // However busy the PC is: until this process had 100 ms of a processor.
    let to = loop {
        let now = counters::look(&drives).unwrap();
        if now.ours >= from.ours + SECOND / 10 {
            break now;
        }
        (0..100_000).for_each(|i| n = std::hint::black_box(n + i));
    };
    assert!(to.all > from.all && to.idle >= from.idle);
    let load = between(&from, &to, &[Some('C')], 1, None).unwrap();
    assert!(load.disk.is_some(), "{load:?}");
}

#[test]
fn a_folder_that_is_not_there_has_no_drive() {
    assert!(Drive::of(Path::new(r"Q:\no such drive\here")).is_none());
}

/// The one test of the process's state.
#[test]
fn figures_come_a_second_apart_and_those_of_a_child_stand_in_their_place() {
    let folder = tempfile::tempdir().unwrap();
    folders(&[folder.path(), folder.path()]);
    assert_eq!(with(|state| state.drives.len()), 1, "one drive, named once");
    assert_eq!(now(false), None, "one look has no figures");
    assert_eq!(with(|state| state.looks.len()), 1);
    assert_eq!(now(false), None);
    assert_eq!(with(|state| state.looks.len()), 1, "not before a second");
    let child = Load { used: 12, usable: 4, disk: None, limit: Limit::Other };
    theirs(Some(child));
    assert_eq!(now(true), Some(child));
    ours();
    assert_eq!(now(false), None);
}
