//! The walk's append on a job in memory, with a stand-in of the title's
//! function that prices an entry and compares as the engine does.

use std::cell::Cell;

use enginehook_core::title_loads::{Ask, FIRST_LOADS_PAST, REFUSED};

use super::super::block::job;
use super::*;

const SLOTS: usize = 4;

thread_local! {
    /// What the next entry costs, in the title's units.
    static COST: Cell<i32> = const { Cell::new(0) };
    static CALLS: Cell<u32> = const { Cell::new(0) };
    static FIRST: Cell<bool> = const { Cell::new(false) };
    static TABLE_FULL: Cell<bool> = const { Cell::new(false) };
}

/// Refuses without a write past the job's units, or adds.
extern "system" fn append(job: *mut u8, _page: *const u8, _target: u32, _category: u8) -> u32 {
    CALLS.set(CALLS.get() + 1);
    // SAFETY: the test's job.
    unsafe {
        let units = job.add(job::RESERVED).cast::<i32>();
        let sum = units.read() + COST.get();
        if sum > job.add(job::CAPACITY).cast::<i32>().read() {
            return NO_ROOM;
        }
        if TABLE_FULL.get() {
            return 2;
        }
        units.write(sum);
        for (at, one) in [(job::COUNT, 1), (job::FIRST_LOADS, u32::from(FIRST.get()))] {
            let count = job.add(at).cast::<u32>();
            count.write(count.read() + one);
        }
    }
    0
}

struct Title {
    job: Box<[u64; 20]>,
    slots: Box<[u8; 16 * SLOTS]>,
    table: Box<usize>,
    page: Box<[u16; 4]>,
    /// An empty block for small textures is there.
    ready: bool,
}

impl Title {
    fn new(room: i32) -> Self {
        let slots = Box::new([0u8; 16 * SLOTS]);
        let table = Box::new(slots.as_ptr() as usize);
        let mut title = Self { job: Box::new([0; 20]), slots, table, page: Box::new([0, 0, 0, 2]), ready: false };
        title.set(job::CAPACITY, room);
        title
    }

    fn at(&mut self, at: usize) -> *mut i32 {
        // SAFETY: inside the job.
        unsafe { self.job.as_mut_ptr().cast::<u8>().add(at).cast() }
    }

    fn set(&mut self, at: usize, value: i32) {
        // SAFETY: inside the job.
        unsafe { self.at(at).write(value) }
    }

    fn get(&mut self, at: usize) -> i32 {
        // SAFETY: inside the job.
        unsafe { self.at(at).read() }
    }

    fn ask(&mut self, current: u8, target: u32, cost: i32) -> u32 {
        self.slots[16 * 2 + SLOT_LEVEL] = current;
        COST.set(cost);
        CALLS.set(0);
        FIRST.set(current == 0);
        let f = facts_of(&self.table);
        let ready = self.ready;
        // SAFETY: the test's job, page record and slot table.
        unsafe { admit_with(&f, (self.job.as_mut_ptr().cast(), self.page.as_ptr().cast(), target, 0), || ready) }
    }
}

fn facts_of(table: &usize) -> Facts {
    Facts {
        layout_table: 0,
        slot_table: table as *const usize as usize,
        pending_head: 0,
        done_head: 0,
        done_tail: 0,
        release: 0,
        batch_seq: 0,
        file_offset: 0,
        stream_source: 0,
        texture_update: 0,
        slot_construct: 0,
        submit: 0,
        job_append: append as *const () as usize,
        descriptor_init: 0,
        resource_replace: 0,
        page_locks: 0,
        lock_acquire: 0,
        lock_release: 0,
        frame: 0,
        gate: 0,
    }
}

#[test]
fn with_room_the_title_is_asked_once_and_its_answer_stays() {
    let mut title = Title::new(1000);
    title.ready = true;
    let mut units = 0;
    for (current, target, cost) in [(3, 1, -40), (2, 1, 1), (0, 1, 1), (0, 4, 350), (1, 3, 80)] {
        units += cost;
        assert_eq!(title.ask(current, target, cost), 0);
        assert_eq!((CALLS.get(), title.get(job::RESERVED), title.get(job::CAPACITY)), (1, units, 1000));
    }
}

#[test]
fn without_room_a_lowering_and_a_lowest_first_load_go_in_and_the_room_is_as_told() {
    // No room at all, as past the limit: the two lists of lowerings, then the
    // first loads, one of them above the lowest level, then the longer ones.
    let mut title = Title::new(0);
    title.ready = true;
    assert_eq!(title.ask(2, 1, 1), 0, "a shorter texture that costs until the longer one goes");
    assert_eq!(title.ask(0, 1, 1), 0);
    assert_eq!((title.get(job::RESERVED), title.get(job::COUNT), title.get(job::CAPACITY)), (2, 2, 0));
    assert_eq!(title.ask(0, 2, 6), NO_ROOM);
    assert_eq!(title.ask(1, 2, 6), NO_ROOM);
    assert_eq!((title.get(job::RESERVED), title.get(job::COUNT), CALLS.get()), (2, 2, 1), "a refusal writes nothing");
    // The table is full in the second call: the title's answer, the room put back.
    TABLE_FULL.set(true);
    assert_eq!((title.ask(0, 1, 1), title.get(job::CAPACITY)), (2, 0));
    TABLE_FULL.set(false);
}

#[test]
fn first_loads_past_the_room_stop_at_the_jobs_bound_and_without_a_block() {
    let mut title = Title::new(0);
    title.ready = true;
    for _ in 0..FIRST_LOADS_PAST {
        assert_eq!(title.ask(0, 1, 1), 0);
    }
    assert_eq!(title.ask(0, 1, 1), NO_ROOM, "the rest in the next frame");
    assert_eq!(title.ask(4, 1, 1), 0, "a lowering has no bound here");
    let mut next = Title::new(0);
    assert_eq!(next.ask(0, 1, 1), NO_ROOM, "no block ready: nothing asks for a heap");
    next.ready = true;
    assert_eq!(next.ask(0, 1, 1), 0, "it stayed in the list and goes in when there is one");
}

#[test]
fn the_titles_answer_stays_and_a_refusal_for_room_is_counted_by_what_was_asked() {
    // The figures are the process's: other tests only add to them.
    let mut title = Title::new(10);
    assert_eq!(title.ask(0, 1, 4), 0);
    assert_eq!((title.get(job::RESERVED), title.get(job::COUNT)), (4, 1));
    TABLE_FULL.set(true);
    assert_eq!(title.ask(0, 1, 1), 2, "its table is full: no matter of room");
    TABLE_FULL.set(false);
    for (current, target, ask) in [(0, 1, Ask::FirstLowest), (0, 3, Ask::FirstAbove), (1, 2, Ask::Raise)] {
        let before = REFUSED.read()[ask as usize];
        assert_eq!(title.ask(current, target, 7), NO_ROOM, "{ask:?}");
        assert!(REFUSED.read()[ask as usize] > before, "{ask:?}");
    }
    assert_eq!((title.get(job::RESERVED), title.get(job::COUNT)), (4, 1), "a refusal writes nothing");
}
