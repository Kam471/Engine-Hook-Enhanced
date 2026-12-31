use super::*;

fn arms(quartets: u32) -> Vec<Arm> {
    (0..u64::from(quartets) * 4).map(|block| place(100, 2, 10, 3, quartets, 100 + block * 10).expect("in the plan").arm).collect()
}

#[test]
fn the_order_is_abba_then_baab() {
    use Arm::{A, B};
    assert_eq!(arms(2), [A, B, B, A, B, A, A, B]);
}

#[test]
fn both_arms_have_the_same_blocks_and_the_same_mean_position() {
    let all = arms(6);
    let at = |arm: Arm| all.iter().enumerate().filter(|(_, a)| **a == arm).map(|(i, _)| i).collect::<Vec<_>>();
    let (a, b) = (at(Arm::A), at(Arm::B));
    assert_eq!(a.len(), b.len());
    // A line over the run falls out of the difference of the arms' means.
    assert_eq!(a.iter().sum::<usize>(), b.iter().sum::<usize>());
    // And so does a curve, over each pair of quartets.
    let squares = |of: &[usize]| of.iter().map(|i| i * i).sum::<usize>();
    assert_eq!(squares(&a), squares(&b));
}

/// Three and four sides: every group holds each twice around its own middle,
/// and as many groups as sides put each side once in each place.
#[test]
fn more_sides_take_turns_in_every_order() {
    use Arm::{A, B, C, D};
    for (sides, start) in [(3u32, vec![A, B, C, C, B, A, B, C, A, A, C, B]), (4, vec![A, B, D, C, C, D, B, A, B, C, A, D])] {
        let n = sides as usize;
        let count = orders(sides).len() as u32;
        let of = |block: u64| place(100, sides, 10, 3, count, 100 + block * 10).map(|p| p.arm);
        let blocks = u64::from(count * group(sides));
        let all: Vec<Arm> = (0..blocks).map(|block| of(block).expect("in the plan")).collect();
        assert_eq!(all[..12], start);
        assert_eq!(of(blocks), None);
        let mut behind = std::collections::BTreeMap::new();
        for order in orders(sides) {
            for pair in order.windows(2) {
                *behind.entry(format!("{pair:?}")).or_insert(0) += 1;
            }
        }
        assert_eq!(behind.len(), n * (n - 1), "each behind every other");
        assert!(behind.values().all(|times| *times == count as usize / n), "as often: {behind:?}");
        for arm in [A, B, C, D].into_iter().take(n) {
            for group in all.chunks(2 * n) {
                let at: Vec<usize> = group.iter().enumerate().filter(|(_, a)| **a == arm).map(|(i, _)| i).collect();
                assert_eq!((at.len(), at.iter().sum::<usize>()), (2, 2 * n - 1), "a line falls out");
            }
            for groups in all.chunks(2 * n * n) {
                let mut firsts: Vec<usize> = groups.chunks(2 * n).map(|group| group.iter().position(|a| *a == arm).unwrap()).collect();
                firsts.sort_unstable();
                assert_eq!(firsts, (0..n).collect::<Vec<_>>(), "a curve falls out");
            }
        }
    }
}

#[test]
fn a_size_is_that_of_the_side() {
    let sizes = [256, 1024, ALL];
    assert_eq!([0, 1, 2, 3, 4].map(|turn| size_on(&sizes, turn)), [0, 0, 256, 1024, ALL]);
    assert_eq!(size_on(&sizes[..1], 3), 0);
    static SITE: Site = Site::new("no-such-size");
    assert_eq!(SITE.size(), 0, "a run without the trial");
    let trial = Trial { name: SIZES[0].into(), sizes: sizes.to_vec(), same: false, block: 21, skip: 5, quartets: 4, passes: vec![], hold: None, counters: vec![], fixed: vec![(SIZES[0].into(), 256)] };
    assert_eq!((trial.sides(), trial.frames()), (4, 4 * 8 * 21));
    let text = plan_text(&trial, 1);
    assert!(text.contains("sides\t4\nsizes\t256,1024,all\n") && text.contains("switches\tstorage-blocks=256\n"), "{text}");
}

#[test]
fn the_first_frames_of_a_block_are_not_counted() {
    let of = |frame| place(100, 2, 10, 3, 1, frame).expect("in the plan");
    assert_eq!(of(100), Place { block: 0, arm: Arm::A, counted: false });
    assert!(!of(102).counted);
    assert!(of(103).counted && of(109).counted);
    assert_eq!(of(110), Place { block: 1, arm: Arm::B, counted: false });
}

#[test]
fn outside_the_plan_there_is_no_place() {
    assert_eq!(place(100, 2, 10, 3, 1, 99), None);
    assert_eq!(place(100, 2, 10, 3, 1, 140), None);
    assert_eq!(place(0, 2, 10, 3, 1, 5), None, "a plan that has not begun");
}

#[test]
fn a_place_answers_its_default_without_a_trial() {
    static SITE: Site = Site::new("no-such-trial");
    assert!(SITE.on(true));
    assert!(!SITE.on(false));
}

#[test]
fn several_passes_have_a_column_each_beside_their_sum() {
    let passes = [Pass::Marker(0x1f), Pass::Phase(58)];
    let text = pass_text(&passes, 7, &[1_000_000, 500_000, 0, 250_000]);
    assert_eq!(text, "frame\tpass_ms\tpass_ms_0x1f\tpass_ms_phase:58\n7\t1.5000\t1.0000\t0.5000\n8\t0.2500\t0.0000\t0.2500\n");
    assert_eq!(pass_text(&passes[..1], 7, &[1_000_000]), "frame\tpass_ms\n7\t1.0000\n");
    assert_eq!(pass_text(&[], 7, &[]), "frame\tpass_ms\n");
}

#[test]
fn the_plan_file_names_the_trial() {
    let trial = Trial { name: "x".into(), sizes: vec![], same: true, block: 40, skip: 10, quartets: 3, passes: ["0x1f", "2", "phase:58"].map(|pass| pass.parse().unwrap()).to_vec(), hold: Some(Duration::from_secs(20)), counters: vec![], fixed: vec![] };
    assert_eq!(trial.frames(), 480);
    assert!(trial.turns("x") && !trial.turns("y"));
    let both = Trial { name: "x+y".into(), ..trial.clone() };
    assert!(both.turns("x") && both.turns("y") && !both.turns("x+y"));
    let held = Trial { fixed: vec![("y".into(), 1), ("z".into(), 0)], ..trial.clone() };
    assert_eq!((held.held("y"), held.held("z"), held.held("x")), (Some((0, 1)), Some((1, 0)), None));
    assert_eq!((held.names("y"), held.names("z"), held.names(&trial.name), held.names("other")), (true, true, true, false));
    assert!(plan_text(&held, 1).contains("switches\ty=on,z=off\n"));
    let text = plan_text(&trial, 77);
    for line in ["name\tx", "sides\t2", "sizes\t\n", "same\t1", "first_frame\t77", "block\t40", "skip\t10", "quartets\t3", "passes\t0x1f,0x2,phase:58", "hold_s\t20"] {
        assert!(text.contains(line), "{line} in {text}");
    }
}
