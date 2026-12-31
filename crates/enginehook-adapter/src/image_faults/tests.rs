//! The rows, the records of the title and what is counted of them.

use enginehook_seam::sitetable::{Field, SiteTable};

use super::hidden::{Seen, asked, key, step};
use super::install::{decode, shape};
use super::lamps::{FIRST_PLACE, Frame, Gap, Lamp, Shadows, frame, shared};
use super::*;

const ROWS: &str = include_str!("../../sites/image-faults.toml");

#[test]
fn the_rows_decode_and_other_rows_are_refused() {
    let table = SiteTable::parse(ROWS).expect("the rows parse");
    assert!(table.verify_sites().is_empty());
    let all: Vec<_> = table.sites.iter().map(|entry| decode(entry).unwrap()).collect();
    assert_eq!(shape(&all), Ok(()));
    for skip in 0..all.len() {
        let mut rest = all.clone();
        let row = rest.remove(skip);
        assert!(shape(&rest).is_err(), "{} missing", row.name);
        rest.extend([row, row]);
        assert!(shape(&rest).is_err(), "{} twice", row.name);
        let mut other = table.sites[skip].clone();
        other.fields.insert("target_rva".to_owned(), Field::Int(row.target as i64 + 1));
        assert!(decode(&other).is_err(), "{} aimed elsewhere", row.name);
        let mut other = table.sites[skip].clone();
        *other.bytes.last_mut().unwrap() ^= 1;
        assert!(decode(&other).is_err(), "{} changed", row.name);
    }
    let questions: Vec<_> = all.iter().filter(|row| row.name.starts_with("box_covered")).collect();
    assert!(questions.len() == 6 && questions.iter().all(|row| row.target == 0x4dd_42b0));
    let audit = audit(&[], &table.image);
    assert!(audit.whole.is_ok() && !audit.accepted(), "an empty image holds none of the bytes");
}

fn lamp(number: u64, place: u32, tier: u8) -> Lamp {
    Lamp { number, kind: 2, marks: 6, cached: false, place, tier }
}

#[test]
fn a_lamp_is_read_from_the_titles_record() {
    let mut records = vec![0u64; 2 * 752 / 8];
    let at = records.as_mut_ptr() as usize;
    let (count, limit) = (2i32, 2u8);
    // SAFETY: records of our own, two of 752 bytes.
    let got = unsafe {
        ((at + 752) as *mut u32).write(3);
        ((at + 752 + 568) as *mut u64).write(77);
        ((at + 752 + 576) as *mut u32).write(0x46);
        ((at + 752 + 580) as *mut i16).write(-1);
        ((at + 752 + 582) as *mut i16).write(84 + 11);
        ((at + 752 + 596) as *mut u8).write(1);
        let words = [&raw const count as usize, &raw const limit as usize];
        frame(&At { lamps_done: 0, lamp_asks: 0, room_done: 0, box_covered: 0, records: at, count: words[0], limit: words[1], matrix: 0, place: 0, outside: 0 })
    };
    // The first record has a place that is no map of a frame.
    let want = Lamp { number: 77, kind: 3, marks: 0x46, cached: false, place: 11, tier: 1 };
    assert_eq!(got, Frame { lamps: vec![want], full: true });
    assert!(want.small_in_middle() && !lamp(1, 12, 1).small_in_middle() && !lamp(1, 11, 2).small_in_middle());
}

#[test]
fn two_lamps_share_a_map_only_where_both_draw() {
    let of = |cached, marks| Lamp { cached, marks, ..lamp(1, 11, 2) }.draws();
    // Moving casters, still ones, both; a changed cached lamp; a finished one.
    assert_eq!([0, 2, 4, 6].map(|marks| of(false, marks)), [false, true, true, true]);
    assert_eq!([0, 2, 4, 6, 0x42, 0x40].map(|marks| of(true, marks)), [false, false, false, true, true, false]);
    assert!(!of(false, 0x406));
    let pairs = |lamps: &[Lamp]| shared(lamps).map(|(a, b)| (a.number, b.number)).collect::<Vec<_>>();
    let quiet = Lamp { marks: 0, ..lamp(4, 11, 1) };
    assert_eq!(pairs(&[lamp(1, 11, 2), lamp(2, 10, 2), lamp(3, 11, 1), quiet]), [(1, 3)]);
    assert_eq!(pairs(&[lamp(1, 11, 2), quiet]), []);
}

#[test]
fn a_shadow_that_is_gone_for_a_moment_is_a_gap_once() {
    let run = |frames: &[(bool, bool)]| {
        let (mut shadows, mut gaps) = (Shadows::default(), Vec::new());
        for &(has, asks) in frames {
            // A lamp and its copy have one number.
            let lamps = if has { vec![lamp(7, 3, 2), lamp(7, 4, 2)] } else { vec![] };
            shadows.frame(&Frame { lamps, full: !has }, if asks { &[7] } else { &[] }, |gap| gaps.push(gap));
        }
        gaps
    };
    let with = [(true, true); 5];
    let around = |without: &[(bool, bool)]| [&with[..], without, &with[..]].concat();
    let gap = |frames, asked| Gap { lamp: 7, frames, asked, full: true };
    assert_eq!(run(&around(&[(false, true)])), [gap(1, true)]);
    assert_eq!(run(&around(&[(false, true), (false, false), (false, true)])), [gap(3, false)]);
    assert_eq!(run(&around(&[(false, true); 4])), [], "given up");
    assert_eq!(run(&[&with[1..], &[(false, true), (true, true)]].concat()), [], "it had just come");
    assert_eq!(run(&around(&[])), []);
}

#[test]
fn a_box_covered_for_a_moment_is_a_gap_once() {
    // One answer a frame: covered or not, and the camera's number.
    let run = |answers: &[(bool, u32)]| {
        let mut seen = None;
        let steps = answers.iter().enumerate().filter_map(|(n, &(covered, view))| {
            let (now, gap) = step(seen, 100 + n as u32, covered, view);
            // The same question once more in the frame changes nothing.
            assert_eq!(step(Some(now), 100 + n as u32, !covered, view), (now, None));
            seen = Some(now);
            gap.map(|gap| (n, gap.frames, gap.still))
        });
        steps.collect::<Vec<_>>()
    };
    let open = [(false, 1); 5];
    assert_eq!(run(&[&open[..], &[(true, 1), (false, 1)], &open].concat()), [(6, 1, true)]);
    assert_eq!(run(&[&open[..], &[(true, 2); 3], &[(false, 3)]].concat()), [(8, 3, false)]);
    assert_eq!(run(&[&open[..], &[(true, 1); 4], &open].concat()), [], "covered, not for a moment");
    assert_eq!(run(&[&open[1..], &[(true, 1), (false, 1)]].concat()), [], "it had just come");
    assert_eq!(run(&[&[(true, 1)], &open[..]].concat()), [], "covered from the start");
    // Not asked for in three frames: it starts anew.
    let old = Seen { frame: 10, view: 0, seen: 9, covered: 1 };
    assert!(step(Some(old), 12, false, 0).1.is_some() && step(Some(old), 13, false, 0).1.is_none());
}

#[test]
fn the_table_of_boxes_keeps_each_box_apart() {
    let boxes: Vec<_> = (0..200u64).map(|n| key(n % 6, [[n, 0], [1, 2], [3, 4]])).collect();
    let mut gaps = 0;
    for frame in 1000..1012 {
        for (n, &key) in boxes.iter().enumerate() {
            let covered = n % 2 == 0 && frame == 1006;
            gaps += usize::from(asked(key, frame, covered, 5).is_some_and(|gap| gap.still && gap.frames == 1));
        }
    }
    assert_eq!(gaps, 100);
}

#[test]
fn a_draw_counts_only_into_a_map_that_two_lamps_have() {
    let before = SHARED_DRAWS.totals().events;
    let now = FRAME.load(Relaxed);
    SHARED[19][3].store(now, Relaxed);
    drawn(FIRST_PLACE + 19, 3);
    drawn(FIRST_PLACE + 19, 2);
    drawn(FIRST_PLACE + 20, 3);
    drawn(FIRST_PLACE - 1, 3);
    assert_eq!(SHARED_DRAWS.totals().events - before, 1);
}
