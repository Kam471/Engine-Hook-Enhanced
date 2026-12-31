//! The rows and their refusals, the wait and its limits, and the hook over
//! functions of ours.

use std::sync::atomic::{AtomicU8, AtomicU32, Ordering::Relaxed};
use std::time::{Duration, Instant};

use enginehook_seam::sitetable::{Field, ImageIdentity, SiteTable};

use super::install::{decode, install_table, shape};
use super::{ASKS, Limits, QUESTION, QUEUE, Question, Waited, queue_asked};

const ROWS: &str = include_str!("../../sites/title-saves.toml");
const LONG: Duration = Duration::from_secs(30);
const SHORT: Duration = Duration::from_millis(30);

#[test]
fn the_rows_decode_and_other_rows_are_refused() {
    let table = SiteTable::parse(ROWS).expect("the rows parse");
    assert!(table.verify_sites().is_empty());
    let rows: Vec<_> = table.sites.iter().map(|site| decode(site).unwrap()).collect();
    assert!(shape(&rows).is_ok());
    for wrong in [&rows[..2], &[rows[0], rows[2], rows[1]], &[]] {
        assert_eq!(shape(wrong).unwrap_err().to_string(), "title-saves-site-row");
    }
    let mut changed = table.clone();
    changed.sites[1].fields.insert("form".into(), Field::Str("detour".into()));
    assert_eq!(decode(&changed.sites[1]).unwrap_err().to_string(), "title-saves-site-row");
}

#[test]
fn another_image_and_other_bytes_are_refused_by_name() {
    let table = SiteTable::parse(ROWS).unwrap();
    let other = ImageIdentity { size: table.image.size.map(|size| size + 1), ..table.image.clone() };
    assert_eq!(install_table(&table, 0, &other).unwrap_err().to_string(), "title-saves-image-mismatch");
    let mut near = table.clone();
    for (site, rva) in near.sites.iter_mut().zip([0u64, 16, 32]) {
        site.rva = Some(rva);
    }
    let image = vec![0u8; 64];
    let refused = install_table(&near, image.as_ptr() as usize, &near.image).unwrap_err();
    assert_eq!(refused.to_string(), "title-saves-site-bytes");
    assert!(image.iter().all(|byte| *byte == 0));
}

/// A wait on another thread, and the answers the title's updates give it.
fn waited(limits: Limits, updates: &[bool]) -> Waited {
    let question = Question::new();
    std::thread::scope(|scope| {
        let wait = scope.spawn(|| question.wait(limits));
        for busy in updates {
            while !question.asked.load(Relaxed) {
                std::thread::yield_now();
            }
            question.answer(|| *busy);
            std::thread::sleep(Duration::from_millis(5));
        }
        wait.join().unwrap()
    })
}

#[test]
fn the_wait_ends_with_the_title_s_own_answer() {
    let limits = Limits { answer: LONG, done: LONG };
    let began = Instant::now();
    assert_eq!(waited(limits, &[false]), Waited::None);
    assert_eq!(waited(limits, &[true, true, false]), Waited::Finished);
    assert!(began.elapsed() < LONG);
}

#[test]
fn the_wait_has_a_limit_for_each_silence() {
    assert_eq!(waited(Limits { answer: SHORT, done: LONG }, &[]), Waited::Silent);
    assert_eq!(waited(Limits { answer: LONG, done: SHORT }, &[true]), Waited::Late);
}

#[test]
fn nobody_is_asked_in_play() {
    let question = Question::new();
    question.answer(|| panic!("asked while no end is under way"));
    assert_eq!(*question.answer.lock().unwrap(), None);
}

#[test]
fn the_title_s_answer_is_kept_and_both_of_ours_count() {
    static ASKED: AtomicU32 = AtomicU32::new(0);
    static AUTOSAVE: AtomicU8 = AtomicU8::new(0);
    static SAVING: AtomicU8 = AtomicU8::new(0);
    extern "system" fn queue() -> usize {
        ASKED.fetch_add(1, Relaxed);
        5
    }
    extern "system" fn autosave() -> u8 {
        AUTOSAVE.load(Relaxed)
    }
    extern "system" fn saving() -> u8 {
        SAVING.load(Relaxed)
    }
    QUEUE.store(queue as *const () as usize, Relaxed);
    ASKS[0].store(autosave as *const () as usize, Relaxed);
    ASKS[1].store(saving as *const () as usize, Relaxed);
    let last = || *QUESTION.answer.lock().unwrap();
    assert_eq!(queue_asked(), 5);
    assert_eq!((ASKED.load(Relaxed), last()), (1, None));
    QUESTION.asked.store(true, Relaxed);
    for (one, two, busy) in [(0, 0, false), (1, 0, true), (0, 1, true), (0, 0, false)] {
        AUTOSAVE.store(one, Relaxed);
        SAVING.store(two, Relaxed);
        assert_eq!(queue_asked(), 5);
        assert_eq!(last(), Some(busy));
    }
    QUESTION.asked.store(false, Relaxed);
}
