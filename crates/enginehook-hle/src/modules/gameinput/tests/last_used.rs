use super::*;

use LastUsed::{Keyboard, Pad, Unknown};

const MS: u64 = 1000;

/// A player with both devices, polled every 8 ms.
struct Table {
    devices: Devices,
    last: LastUsed,
    now: u64,
    hands: Hands,
    pad: Option<PadState>,
}

impl Table {
    fn new(last: LastUsed) -> Table {
        let mut table = Table {
            devices: Devices::default(),
            last,
            now: 10_000 * MS,
            hands: Hands { here: true, ..Default::default() },
            pad: Some(PadState::default()),
        };
        table.poll();
        table.wait(1000);
        table
    }

    fn poll(&mut self) -> LastUsed {
        self.now += 8 * MS;
        self.last = self.devices.step(self.last, &self.hands, &[self.pad, None, None, None], self.now);
        (self.hands.moved, self.hands.notched) = ((0, 0), false);
        self.last
    }

    fn wait(&mut self, ms: u64) -> LastUsed {
        for _ in 0..ms / 8 {
            self.poll();
        }
        self.last
    }

    fn key(&mut self, vk: u8, down: bool) -> LastUsed {
        let bit = 1 << (vk & 63);
        let word = &mut self.hands.down[usize::from(vk >> 6)];
        *word = if down { *word | bit } else { *word & !bit };
        self.poll()
    }

    fn mouse(&mut self, dx: i32, dy: i32) -> LastUsed {
        self.hands.moved = (dx, dy);
        self.poll()
    }

    fn pad(&mut self, pad: PadState) -> LastUsed {
        self.pad = Some(pad);
        self.poll()
    }
}

fn stick(x: f32, y: f32) -> PadState {
    PadState { left_x: x, left_y: y, ..Default::default() }
}

fn press(buttons: u32) -> PadState {
    PadState { buttons, ..Default::default() }
}

#[test]
fn a_pad_that_is_there_is_the_first_device() {
    assert_eq!(Table::new(Unknown).last, Pad);
    let mut none = Table { pad: None, last: Unknown, ..Table::new(Unknown) };
    assert_eq!(none.wait(50), Unknown);
    assert_eq!(none.key(b'W', true), Keyboard);
}

#[test]
fn a_press_changes_the_device_in_the_same_poll() {
    let mut t = Table::new(Pad);
    assert_eq!(t.key(b'W', true), Keyboard);
    t.key(b'W', false);
    t.wait(1000);
    assert_eq!(t.pad(press(A)), Pad);
    t.pad(press(0));
    t.wait(1000);
    assert_eq!(t.key(1, true), Keyboard, "a mouse button");
    t.key(1, false);
    t.wait(1000);
    assert_eq!(t.pad(PadState { right_trigger: 0.5, ..Default::default() }), Pad);
    t.pad(press(0));
    t.wait(1000);
    t.hands.notched = true;
    assert_eq!(t.poll(), Keyboard, "the mouse wheel");
    t.wait(1000);
    assert_eq!(t.pad(stick(0.0, 0.9)), Pad);
    t.pad(stick(0.0, 0.0));
    t.wait(1000);
    assert_eq!(t.mouse(40, 3), Keyboard);
}

#[test]
fn drift_jitter_and_a_finger_that_rests_change_nothing() {
    let mut t = Table::new(Keyboard);
    for i in 0..200 {
        let shake = if i % 2 == 0 { 0.02 } else { -0.02 };
        assert_eq!(t.pad(stick(0.2 + shake, -0.1)), Keyboard);
        assert_eq!(t.pad(PadState { left_trigger: 0.1 + shake, ..stick(0.2, 0.0) }), Keyboard);
    }
    let mut t = Table::new(Pad);
    for i in 0..200 {
        assert_eq!(t.mouse(if i % 2 == 0 { 8 } else { -8 }, 2 - i % 5), Pad);
    }
    for _ in 0..50 {
        assert_eq!(t.mouse(6, 0), t.wait(160), "a table that shakes");
        assert_eq!(t.last, Pad);
    }
}

#[test]
fn a_device_plugged_in_with_something_held_is_not_used() {
    let mut t = Table::new(Keyboard);
    t.pad = None;
    t.poll();
    assert_eq!(t.pad(PadState { buttons: A, ..stick(1.0, 0.0) }), Keyboard);
    assert_eq!(t.wait(2000), Keyboard);
    assert_eq!(t.pad(PadState { buttons: A | B, ..stick(1.0, 0.0) }), Pad);
}

#[test]
fn keys_typed_in_another_window_are_not_the_titles() {
    let mut t = Table::new(Pad);
    t.hands.here = false;
    assert_eq!((t.key(b'W', true), t.mouse(500, 0)), (Pad, Pad));
    t.hands.here = true;
    assert_eq!(t.wait(1000), Pad, "still held as the window comes back");
    t.key(b'W', false);
    assert_eq!(t.key(b'W', true), Keyboard);
}

#[test]
fn a_movement_does_not_take_over_from_a_device_in_use() {
    let mut t = Table::new(Pad);
    t.pad(stick(0.0, 1.0));
    for _ in 0..200 {
        assert_eq!(t.mouse(50, 0), Pad, "the stick is held");
    }
    t.pad(stick(0.0, 0.0));
    let changed = (0..100).position(|_| t.mouse(50, 0) == Keyboard).unwrap();
    assert!((45..60).contains(&changed), "{changed} polls after it is let go");
}

#[test]
fn both_in_use_change_the_pictures_seldom_and_the_last_press_stays() {
    let mut t = Table::new(Pad);
    let (mut changes, mut before) = (0, t.last);
    for i in 0..250 {
        t.key(b'W', i % 2 == 0);
        t.pad(press(if i % 2 == 0 { 0 } else { A }));
        changes += u32::from(t.last != before);
        before = t.last;
    }
    // Four seconds, at least 0.4 s for each.
    assert!((1..=10).contains(&changes), "{changes}");
    let mut t = Table::new(Pad);
    assert_eq!(t.key(b'W', true), Keyboard);
    t.key(b'W', false);
    assert_eq!(t.pad(press(A)), Keyboard, "too soon");
    t.pad(press(0));
    assert_eq!(t.wait(450), Pad, "but it was the last press");
}

#[test]
fn the_pad_in_use_is_the_one_last_pressed_while_it_is_there() {
    let mut devices = Devices::default();
    let (still, hands) = (PadState::default(), Hands { here: true, ..Default::default() });
    let pressed = PadState { buttons: 1, ..still };
    let mut both = [Some(still), None, Some(still), None];
    devices.step(Unknown, &hands, &both, 8 * MS);
    assert_eq!(devices.pad_in_use(Pad, &both), Some(0), "none was used: the first there is");
    both[2] = Some(pressed);
    devices.step(Pad, &hands, &both, 16 * MS);
    assert_eq!(devices.pad_in_use(Pad, &both), Some(2));
    assert_eq!(devices.pad_in_use(Keyboard, &both), None);
    both[2] = None;
    devices.step(Pad, &hands, &both, 24 * MS);
    assert_eq!(devices.pad_in_use(Pad, &both), Some(0), "it was unplugged");
    assert_eq!(devices.pad_in_use(Pad, &[None; PADS]), None);
}

/// Two pads, polled every 8 ms: the slot in use after each poll.
struct TwoPads(Devices, u64);

impl TwoPads {
    fn new() -> TwoPads {
        let mut two = TwoPads(Devices::default(), 10_000 * MS);
        two.poll(PadState::default(), PadState::default(), 1);
        two
    }

    fn poll(&mut self, first: PadState, second: PadState, times: usize) -> Option<usize> {
        let pads = [Some(first), Some(second), None, None];
        for _ in 0..times {
            self.1 += 8 * MS;
            self.0.step(Pad, &Hands::default(), &pads, self.1);
        }
        self.0.pad_in_use(Pad, &pads)
    }
}

#[test]
fn another_pad_takes_over_once_the_one_in_use_rests() {
    let still = PadState::default();
    let (pressed, other) = (PadState { buttons: 1, ..still }, PadState { buttons: 2, ..still });
    let mut two = TwoPads::new();
    assert_eq!(two.poll(pressed, still, 1), Some(0));
    // Both at work: the first keeps its place.
    for _ in 0..50 {
        assert_eq!(two.poll(still, other, 1), Some(0));
        assert_eq!(two.poll(pressed, still, 1), Some(0));
    }
    assert_eq!(two.poll(still, still, 60), Some(0), "at rest it is still the last used");
    assert_eq!(two.poll(still, other, 1), Some(1), "a press counts at once");
    assert_eq!(two.poll(pressed, other, 1), Some(1), "and the choice stays a while");
}

#[test]
fn a_movement_does_not_take_over_from_a_pad_that_is_held() {
    let still = PadState::default();
    let (held, pushed) = (PadState { buttons: 1, ..still }, PadState { left_x: 0.9, ..still });
    let mut two = TwoPads::new();
    assert_eq!(two.poll(held, still, 100), Some(0));
    assert_eq!(two.poll(held, pushed, 1), Some(0));
    assert_eq!(two.poll(still, still, 60), Some(0));
    assert_eq!(two.poll(still, pushed, 1), Some(1));
}
