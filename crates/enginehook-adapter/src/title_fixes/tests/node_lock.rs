//! The three places that ask whether an animation node is left out run as
//! code, the title's and ours, in a step written after the title's.

use std::cell::Cell;

use super::super::node_lock::stub;
use super::patched::{Page, patched};
use super::*;

/// Where the stand-in for the title's question, and our stub, lie in a page.
const QUESTION: usize = 0x200;
const STUB: usize = 0x300;

thread_local! {
    /// Physics moves the body, and how often that was asked.
    static FALLS: Cell<bool> = const { Cell::new(false) };
    static ASKED: Cell<u32> = const { Cell::new(0) };
}

/// The title's question, `(parameters, body)`.
extern "system" fn question(parameters: usize, body: usize) -> u8 {
    assert_eq!((parameters, body), (0x11, 0x22), "the title's own arguments");
    ASKED.set(ASKED.get() + 1);
    u8::from(FALLS.get())
}

/// The call of a place, `(task, kind)`: 1 leaves the node out.
struct Place(Page);

impl Place {
    fn new(window: &[u8], stub: &[u8]) -> Place {
        let head = [
            0x56, 0x41, 0x57, // push rsi, r15
            0x48, 0x83, 0xEC, 0x28, // sub rsp, 28h
            0x48, 0x89, 0xCE, 0x49, 0x89, 0xD7, // mov rsi, rcx; mov r15, rdx
            0xB9, 0x11, 0, 0, 0, 0xBA, 0x22, 0, 0, 0, // mov ecx, 11h; mov edx, 22h
        ];
        let tail = [0x0F, 0xB6, 0xC0, 0x48, 0x83, 0xC4, 0x28, 0x41, 0x5F, 0x5E, 0xC3];
        let asks = [&[0xFF, 0x25, 0, 0, 0, 0][..], &(question as *const () as u64).to_le_bytes()].concat();
        Place(Page::new(&[(0, &[&head[..], window, &tail].concat()), (QUESTION, &asks), (STUB, stub)]))
    }

    /// `call` of what lies at `to` of the page.
    fn calling(to: usize) -> [u8; 5] {
        let [a, b, c, d] = (to as u32 - (23 + 5)).to_le_bytes();
        [0xE8, a, b, c, d]
    }

    fn leaves_out(&self, task: &[u8; 0x68], timed: bool) -> bool {
        // SAFETY: the page's own code, which keeps the registers a function must.
        let ask: extern "system" fn(*const u8, u64) -> u32 = unsafe { std::mem::transmute(self.0.0) };
        ask(task.as_ptr(), u64::from(timed)) != 0
    }
}

/// A node with its lock, the driver's question and that of the two halves.
struct Node {
    driver: Place,
    halves: [Place; 2],
    task: [u8; 0x68],
    /// 1: free.
    lock: i32,
}

impl Node {
    fn new(ours: bool) -> Node {
        let half = |name: &str| Place::new(&if ours { patched(name).2 } else { Place::calling(QUESTION).to_vec() }, &[]);
        let to = if ours { STUB } else { QUESTION };
        let driver = Place::new(&Place::calling(to), &stub(question as *const () as usize));
        let mut task = [0; 0x68];
        task[0x60] = 0b11;
        Node { driver, halves: [half("node_step_untimed"), half("node_step_timed")], task, lock: 1 }
    }

    /// One half of a step: the lock is taken at the beginning, given at the end.
    fn half(&mut self, timed: bool, begins: bool) {
        if !self.halves[usize::from(timed)].leaves_out(&self.task, timed) {
            self.lock += if begins { -1 } else { 1 };
        }
    }

    /// One visit of the driver; `below` is what runs between the halves, and
    /// says whether the step has to wait.
    fn visit(&mut self, timed: bool, below: impl FnOnce() -> bool) {
        if self.driver.leaves_out(&self.task, timed) {
            return;
        }
        let bit = if timed { 1 } else { 2 };
        if self.task[0x60] & bit == 0 {
            self.half(timed, false);
            self.task[0x60] |= bit;
            return;
        }
        self.half(timed, true);
        if below() {
            self.task[0x60] &= !bit;
        } else {
            self.half(timed, false);
        }
    }
}

fn falls(now: bool) {
    FALLS.set(now);
}

#[test]
fn a_node_whose_body_falls_in_the_middle_of_its_step_gives_its_lock_back() {
    for timed in [false, true] {
        for ours in [false, true] {
            let free = if ours { 1 } else { 0 };
            // The step waits; the body falls before it goes on.
            let mut node = Node::new(ours);
            falls(false);
            node.visit(timed, || true);
            assert_eq!(node.lock, 0);
            falls(true);
            node.visit(timed, || false);
            assert_eq!(node.lock, free, "timed {timed}, ours {ours}");
            // The body falls while the step runs without a wait.
            let mut node = Node::new(ours);
            falls(false);
            node.visit(timed, || {
                falls(true);
                false
            });
            assert_eq!((node.lock, node.task[0x60]), (free, 0b11));
        }
    }
}

#[test]
fn a_node_that_is_left_out_at_the_beginning_stays_left_out() {
    for ours in [false, true] {
        for timed in [false, true] {
            let mut node = Node::new(ours);
            falls(true);
            node.visit(timed, || panic!("nothing runs below it"));
            assert_eq!((node.lock, node.task[0x60]), (1, 0b11));
            falls(false);
            node.visit(timed, || false);
            node.visit(!timed, || false);
            assert_eq!((node.lock, node.task[0x60]), (1, 0b11));
        }
    }
}

#[test]
fn only_an_open_step_of_the_same_kind_goes_on_unasked() {
    let node = Node::new(true);
    falls(true);
    for (state, timed, asks) in [(0b11, true, true), (0b11, false, true), (0b10, true, false), (0b10, false, true), (0b01, true, true), (0b01, false, false)] {
        let mut task = node.task;
        // The other bits of the byte say what is left to do, not this.
        for others in [0, 0x30] {
            task[0x60] = state | others;
            ASKED.set(0);
            assert_eq!(node.driver.leaves_out(&task, timed), asks, "{state:#b} {timed}");
            assert_eq!(ASKED.get(), u32::from(asks));
        }
    }
}

#[test]
fn a_half_that_asks_something_else_is_refused() {
    use enginehook_seam::sitetable::{blake3_hex, SiteTable};
    let mut table: SiteTable = table();
    let image = FakeImage::new(&table);
    let row = table.sites.iter_mut().find(|row| row.name == "node_step_timed").unwrap();
    row.bytes[1] ^= 1;
    row.blake3 = blake3_hex(&row.bytes);
    let refusal = install_table(&table, image.base, &table.image, Fixes::NONE.with(Fix::NodeLock)).unwrap_err();
    assert_eq!(refusal.name(), "title-fixes-site-row");
}
