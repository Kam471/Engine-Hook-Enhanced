//! Retained content (module `retained`): who leaves first in the two rooms and
//! what one lends the other, one entry per content, and an entry that leaves
//! goes by the ordinary retirement.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

use enginehook_contract::plan::{BufferFlags, BufferPlan};

use super::*;
use crate::budget::{Rooms, SMALL_MOST};

pub(super) const KIB: u64 = 1 << 10;

/// The queue clocks are the test's; a host is its number.
#[derive(Default)]
pub(super) struct Card {
    created: AtomicU64,
    pub(super) issued: Mutex<QueueUse>,
    pub(super) retired: Mutex<QueueUse>,
    destroyed: Mutex<Vec<u64>>,
}

impl Backend for Card {
    type Host = u64;

    fn create_view(&self, _: &u64, _: &Plan, _: u64) -> Result<(u64, Published), Refusal> {
        Err(Refusal::new("fake-view"))
    }
    fn create(&self, _: &Plan) -> Result<(u64, Published), Refusal> {
        let id = self.created.fetch_add(1, SeqCst);
        Ok((id, Published { resource: 0x1000 + id as usize, gpu_va: 0, mapped: 0 }))
    }
    fn upload(&self, _: &u64, _: &Plan, _: &[u8], _: Dst) -> Result<u64, Refusal> {
        Err(Refusal::new("fake-upload"))
    }
    fn load(&self, _: &u64, _: &Plan, _: &Load) -> Result<Proof, Refusal> {
        Err(Refusal::new("fake-load"))
    }
    fn completed(&self) -> Proof {
        Proof::copy(0)
    }
    fn queue_issued(&self) -> QueueUse {
        *self.issued.lock().unwrap()
    }
    fn queue_completed(&self) -> QueueUse {
        *self.retired.lock().unwrap()
    }
    fn queue_retired(&self) -> QueueUse {
        *self.retired.lock().unwrap()
    }
    fn measure(&self, _: &u64, _: &Plan) -> Measure {
        Measure::default()
    }
    fn destroy(&self, hosts: Vec<u64>) {
        self.destroyed.lock().unwrap().extend(hosts);
    }
}

/// Room for small content alone, and for the rest alone.
fn small(bytes: u64) -> Rooms {
    Rooms { small: bytes, large: 0 }
}

pub(super) fn large(bytes: u64) -> Rooms {
    Rooms { small: 0, large: bytes }
}

pub(super) fn book(rooms: Rooms) -> ResourceBook<Card> {
    let book = ResourceBook::new(Card::default());
    book.bound_retained(rooms).unwrap();
    book
}

pub(super) fn made(book: &ResourceBook<Card>) -> Key {
    let plan = BufferPlan { size: 256, stride: 0, flags: BufferFlags::default(), purpose: Purpose::GpuOnly };
    book.create(Plan::Buffer(plan)).unwrap().0
}

pub(super) fn destroyed(book: &ResourceBook<Card>) -> Vec<u64> {
    book.collect();
    std::mem::take(&mut *book.backend().destroyed.lock().unwrap())
}

#[test]
fn dropped_content_answers_the_next_ask_with_the_same_entry() {
    let book = book(small(100));
    let key = made(&book);
    assert!(book.retain(key, Content(1), 60).unwrap());
    assert_eq!((book.retained_bytes(), book.retained_len()), (60, 1));
    assert!(destroyed(&book).is_empty(), "it is live");
    assert_eq!(book.reuse(Content(2), |_, _| true).unwrap(), None, "another content");
    assert_eq!(book.reuse(Content(1), |&host, _| host == 0).unwrap(), Some(key));
    assert_eq!((book.retained_bytes(), book.retained_len()), (0, 0));
    assert_eq!(book.reuse(Content(1), |_, _| true).unwrap(), None, "handed out once");
    book.with(key, |_, _| ()).expect("the asker's, and live");
}

#[test]
fn nothing_stays_without_a_bound_or_past_it() {
    let none = ResourceBook::new(Card::default());
    let key = made(&none);
    assert!(!none.retain(key, Content(1), 1).unwrap(), "no bound was set");
    assert_eq!(destroyed(&none), [0]);
    let book = book(small(100));
    let key = made(&book);
    assert!(!book.retain(key, Content(1), 101).unwrap());
    assert_eq!((destroyed(&book), book.retained_bytes()), (vec![0], 0));
}

#[test]
fn the_oldest_leaves_first_and_only_past_the_bound() {
    let book = book(small(100));
    let keys: Vec<Key> = (0..4).map(|_| made(&book)).collect();
    for (at, &key) in keys.iter().enumerate() {
        book.retain(key, Content(at as u128), 25).unwrap();
    }
    assert_eq!(book.bound_retained(small(100)).unwrap(), 0, "full, not past");
    // The first comes back and is dropped again: it is the newest now.
    assert_eq!(book.reuse(Content(0), |_, _| true).unwrap(), Some(keys[0]));
    book.retain(keys[0], Content(0), 25).unwrap();
    assert_eq!(book.bound_retained(small(60)).unwrap(), 2);
    assert_eq!(destroyed(&book), [1, 2]);
    assert_eq!(book.retained_bytes(), 50);
    assert_eq!(book.bound_retained(Rooms::NONE).unwrap(), 2);
    assert_eq!(destroyed(&book), [3, 0]);
    assert!(book.is_empty());
}

#[test]
fn of_two_entries_of_one_content_the_larger_stays() {
    let book = book(small(100));
    let (small, large, late) = (made(&book), made(&book), made(&book));
    assert!(book.retain(small, Content(1), 20).unwrap());
    assert!(book.retain(large, Content(1), 80).unwrap(), "the larger takes its place");
    assert_eq!((destroyed(&book), book.retained_bytes()), (vec![0], 80));
    assert!(!book.retain(late, Content(1), 20).unwrap(), "the smaller goes");
    assert_eq!((destroyed(&book), book.retained_bytes(), book.retained_len()), (vec![2], 80, 1));
    assert_eq!(book.reuse(Content(1), |_, _| true).unwrap(), Some(large));
}

#[test]
fn an_entry_too_short_for_the_ask_is_released() {
    let book = book(small(100));
    let key = made(&book);
    book.retain(key, Content(1), 20).unwrap();
    assert_eq!(book.reuse(Content(1), |_, _| false).unwrap(), None);
    assert_eq!((destroyed(&book), book.retained_bytes()), (vec![0], 0));
}

/// Lists recorded while the entry was retained may read it: it waits for
/// what the queues had been given when it left, not when it was dropped.
#[test]
fn an_entry_pushed_out_waits_for_the_queues_of_that_moment() {
    let book = book(small(100));
    let key = made(&book);
    let at = |value| QueueUse([value; QUEUE_CLOCKS]);
    *book.backend().issued.lock().unwrap() = at(5);
    book.retain(key, Content(1), 20).unwrap();
    *book.backend().issued.lock().unwrap() = at(9);
    book.bound_retained(Rooms::NONE).unwrap();
    *book.backend().retired.lock().unwrap() = at(8);
    assert!(destroyed(&book).is_empty());
    *book.backend().retired.lock().unwrap() = at(9);
    assert_eq!(destroyed(&book), [0]);
}

#[test]
fn a_key_that_is_not_live_is_refused_and_changes_nothing() {
    let book = book(small(100));
    let (gone, kept) = (made(&book), made(&book));
    book.retain(kept, Content(1), 20).unwrap();
    book.release(gone, QueueUse::NONE).unwrap();
    assert_eq!(destroyed(&book), [0]);
    assert_eq!(book.retain(gone, Content(1), 90).unwrap_err().name(), STALE_KEY.name());
    assert_eq!(book.reuse(Content(1), |_, _| true).unwrap(), Some(kept));
}

/// Drops `count` new entries of `bytes` each, their contents named from `from` on.
fn drop_some(book: &ResourceBook<Card>, from: u128, count: u128, bytes: u64) {
    for content in from..from + count {
        assert!(book.retain(made(book), Content(content), bytes).unwrap());
    }
}

/// Which contents of `from..to` are held.
fn held(book: &ResourceBook<Card>, from: u128, to: u128) -> Vec<u128> {
    let index = book.retained.lock();
    (from..to).filter(|&content| index.holds(Content(content))).collect()
}

#[test]
fn large_content_never_pushes_small_content_out_of_its_room() {
    let rooms = Rooms { small: 4 * SMALL_MOST, large: 1000 * KIB };
    let book = book(rooms);
    drop_some(&book, 0, 4, SMALL_MOST);
    // Ten times the large room goes through, dropped content and levels.
    for turn in 0..50 {
        drop_some(&book, 100 + turn, 1, 200 * KIB);
        book.bound_retained(rooms).unwrap();
    }
    assert_eq!(held(&book, 0, 4), [0, 1, 2, 3]);
    assert_eq!(held(&book, 100, 150), [145, 146, 147, 148, 149], "the newest of the large ones");
    assert_eq!((book.retained_small_bytes(), book.retained_small_len()), (4 * SMALL_MOST, 4));
    assert_eq!(book.retained_bytes(), rooms.total());
    // Nor does small content push a large one out of its own.
    drop_some(&book, 10, 20, SMALL_MOST);
    book.bound_retained(rooms).unwrap();
    assert_eq!(held(&book, 100, 150).len(), 5);
    assert_eq!(book.retained_small_bytes(), rooms.small);
}

#[test]
fn a_room_that_is_not_used_is_lent_and_given_back() {
    let rooms = Rooms { small: 400 * KIB, large: 400 * KIB };
    let book = book(rooms);
    drop_some(&book, 0, 8, 100 * KIB);
    assert_eq!(book.bound_retained(rooms).unwrap(), 0, "the small side leaves its room free");
    drop_some(&book, 100, 2, 50 * KIB);
    assert_eq!(book.bound_retained(rooms).unwrap(), 1, "it takes back what it needs");
    assert_eq!(held(&book, 0, 8), [1, 2, 3, 4, 5, 6, 7]);
    // The other way round.
    drop_some(&book, 102, 14, 50 * KIB);
    assert_eq!(book.bound_retained(rooms).unwrap(), 11);
    assert_eq!((held(&book, 0, 8).len(), held(&book, 100, 116).len()), (4, 8));
    for content in 4..8 {
        let key = book.reuse(Content(content), |_, _| true).unwrap().expect("one of the four that stayed");
        book.release(key, QueueUse::NONE).unwrap();
    }
    drop_some(&book, 116, 8, 50 * KIB);
    assert_eq!(book.bound_retained(rooms).unwrap(), 0, "now the large side leaves its room free");
}

#[test]
fn given_up_levels_stand_on_the_large_side() {
    let book = book(Rooms { small: 100 * KIB, large: 1 << 30 });
    drop_some(&book, 0, 2, 50 * KIB);
    let texture = made(&book);
    book.give_up(texture, super::tests_given_up::up(500 * KIB, 5));
    book.bound_retained(Rooms { small: 100 * KIB, large: 400 * KIB }).unwrap();
    assert_eq!(book.next_shrink().map(|s| s.key), Some(texture), "younger, and past its own room");
    assert_eq!(held(&book, 0, 2), [0, 1]);
}

/// In the small room the entry that is cheapest to read again for its bytes goes
/// first, whatever its age; of equal ones the oldest.
#[test]
fn small_content_leaves_by_what_its_return_costs_for_its_bytes() {
    let book = book(small(200 * KIB));
    drop_some(&book, 0, 2, 4 * KIB);
    drop_some(&book, 2, 2, 64 * KIB);
    drop_some(&book, 4, 1, 16 * KIB);
    assert_eq!(book.bound_retained(small(100 * KIB)).unwrap(), 1);
    assert_eq!(held(&book, 0, 5), [0, 1, 3, 4], "the older of the two largest");
    assert_eq!(book.bound_retained(small(20 * KIB)).unwrap(), 2);
    assert_eq!(held(&book, 0, 5), [0, 1]);
}

/// The clock goes on with what leaves: an entry nobody asks for does not stay for
/// ever because it is short.
#[test]
fn a_short_entry_nobody_asks_for_leaves_in_time() {
    let rooms = small(256 * KIB);
    let book = book(rooms);
    drop_some(&book, 0, 1, 4 * KIB);
    let mut passed = 0;
    while !held(&book, 0, 1).is_empty() {
        passed += 1;
        assert!(passed < 1000, "it never leaves");
        drop_some(&book, passed, 1, 64 * KIB);
        book.bound_retained(rooms).unwrap();
    }
    assert!(passed > 8, "but it outlives larger ones that came after it: {passed}");
}
