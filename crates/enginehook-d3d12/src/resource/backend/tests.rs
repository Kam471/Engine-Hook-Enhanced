use enginehook_core::budget::{Gauge, MARGIN_MIN, Rooms};

use super::{Asked, BUDGET_BELOW_MARGIN, BUDGET_UNAVAILABLE, take_reading};
use crate::residency::MemorySegment;

const GIB: u64 = 1 << 30;

fn windows_gives(budget: u64, usage: u64) -> MemorySegment {
    MemorySegment { budget, usage, ..MemorySegment::default() }
}

/// What the title's loads find: its size less its use, as its getters answer.
fn room(gauge: &Gauge) -> u64 {
    gauge.budget() - gauge.title_used().min(gauge.budget())
}

#[test]
fn a_card_with_too_little_memory_at_the_start_is_refused_by_name() {
    let gauge = Gauge::new();
    let ask = |budget| take_reading(&gauge, &windows_gives(budget, 0), 0, Asked::Start);
    assert_eq!(ask(0), Err(BUDGET_UNAVAILABLE));
    assert_eq!(ask(MARGIN_MIN), Err(BUDGET_BELOW_MARGIN));
    assert_eq!(gauge.budget(), 0, "a refused reading is not published");
    assert_eq!(ask(7 * GIB), Ok(()));
    assert_eq!(gauge.budget(), 7 * GIB - MARGIN_MIN);
}

#[test]
fn a_budget_windows_takes_away_in_play_leaves_no_room_and_does_not_stop_the_game() {
    let frame = Asked::Frame { news: true, refused: false };
    let gauge = Gauge::new();
    take_reading(&gauge, &windows_gives(7 * GIB, 4 * GIB), 0, Asked::Start).unwrap();
    gauge.publish_spare(GIB, 2 * GIB);
    gauge.publish_kept(GIB / 2);
    let before = room(&gauge);
    assert!(before > GIB);
    // Another program in front, then every byte asked for elsewhere. Usage over
    // the budget, and what is left once Windows moved the heaps out.
    for (budget, usage) in [(MARGIN_MIN, 4 * GIB), (GIB, 4 * GIB), (GIB, GIB / 4), (1, 0), (0, 4 * GIB)] {
        assert_eq!(take_reading(&gauge, &windows_gives(budget, usage), 0, frame), Ok(()), "budget {budget}");
        assert_ne!(gauge.budget(), 0, "0 is a gauge nobody published");
        assert_eq!(room(&gauge) >> 16, 0, "budget {budget} usage {usage}: the title counts room in 64 KiB");
        assert_eq!(gauge.keep_rooms(), Rooms::NONE, "what the title let go of is given back");
        assert_eq!(super::super::alloc::reserve::allowance(gauge.budget(), gauge.used()), 0, "no heap made ahead");
    }
    // The other program closes: the next reading gives the room back.
    take_reading(&gauge, &windows_gives(7 * GIB, 4 * GIB), 0, frame).unwrap();
    assert_eq!(room(&gauge), before);
}

#[test]
fn a_heap_windows_refuses_leaves_no_room_until_the_next_reading() {
    let frame = |refused| Asked::Frame { news: true, refused };
    let gauge = Gauge::new();
    take_reading(&gauge, &windows_gives(7 * GIB, 4 * GIB), 0, Asked::Start).unwrap();
    gauge.publish_spare(GIB, 2 * GIB);
    gauge.publish_kept(GIB / 2);
    let before = room(&gauge);
    // The budget says that there is room, the refusal that there is none.
    take_reading(&gauge, &windows_gives(7 * GIB, 4 * GIB), 0, frame(true)).unwrap();
    assert_eq!(room(&gauge) >> 16, 0);
    assert_eq!(gauge.keep_rooms(), Rooms::NONE, "what the title let go of is given back");
    assert_eq!(super::super::alloc::reserve::allowance(gauge.budget(), gauge.used()), 0);
    assert_eq!(gauge.used(), 4 * GIB, "what is held is what Windows says");
    take_reading(&gauge, &windows_gives(7 * GIB, 4 * GIB), 0, frame(false)).unwrap();
    assert_eq!(room(&gauge), before);
}
