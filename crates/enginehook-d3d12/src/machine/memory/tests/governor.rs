use super::*;

const GIB: u64 = 1 << 30;

fn local(requested: u64, moved: u64, all: u64) -> Local {
    Local { requested: requested * MIB, moved: moved * MIB, all: all * MIB }
}

#[test]
fn figures_that_do_not_fit_together_say_nothing() {
    assert_eq!(Local::of(1000, [1, 2, 4, 8, 16], 990).map(|l| (l.here(), l.moved)), Some((969, 31)));
    assert_eq!(Local::of(0, [0; 5], 100), None);
    assert_eq!(Local::of(100, [20; 5], 0), None);
    assert_eq!(Local::of(100, [21; 5], 150), None, "more moved out than asked for");
    assert_eq!(Local::of(100, [0; 5], 99), None, "less in all than the game's own");
    assert_eq!(Local::of(100, [u64::MAX; 5], 150), None);
}

#[test]
fn the_ceiling_leaves_what_others_hold_and_a_twentieth() {
    // A 10 GiB card, 1 GiB of it other programs': 9.5 - 1 GiB, under the budget.
    let card = 10 * GIB;
    let at = |budget: u64, l: Local| ceiling(card, budget, l, BACK_MOST);
    let near = |a: Option<u64>, mib: u64| a.is_some_and(|a| a.abs_diff(mib * MIB) < MIB);
    assert!(near(at(9 * GIB, local(7000, 0, 8024)), 8704), "{:?}", at(9 * GIB, local(7000, 0, 8024)));
    // Windows' own budget is lower: that one.
    assert!(near(at(8 * GIB, local(7000, 0, 8024)), 8192));
    // 300 MiB were moved out: that much less, so that they find a place.
    assert!(near(at(8 * GIB, local(7300, 300, 8024)), 8192 - 300));
    // A few bytes moved are no reason, and there is an end to it.
    assert!(near(at(8 * GIB, local(7004, 4, 8024)), 8192));
    assert!(near(at(9 * GIB, local(9000, 3000, 6000)), 8192), "one GiB at the most");
    assert_eq!(at(8 * GIB, local(100, 0, 10_000)), Some(4 * GIB), "half of the budget stays");
    assert_eq!(at(0, local(100, 0, 200)), None);
    assert_eq!(at(8 * GIB, local(100, 0, 11_000)), None, "a card larger than it says");
}

#[test]
fn it_goes_down_at_once_and_up_after_a_calm_while() {
    let mut rule = Rule::default();
    let used = 5 * GIB;
    assert!(rule.step(0, 8 * GIB, used, 0));
    assert!(!rule.step(200, 8 * GIB, used, 0), "the same again is no news");
    assert!(rule.step(400, 7 * GIB, used, 0) && rule.now == 7 * GIB);
    for ms in [600, 800, 1000, 1200] {
        assert!(!rule.step(ms, 8 * GIB, used, 0), "{ms}");
    }
    assert!(rule.step(1400, 8 * GIB, used, 0) && rule.now == 8 * GIB);
    // Memory moved out in between starts the wait again.
    assert!(rule.step(1600, 7 * GIB, used, 0));
    assert!(!rule.step(1800, 8 * GIB, used, 0));
    assert!(!rule.step(2400, 8 * GIB, used, 16 * MIB) && rule.tight);
    assert!(!rule.step(2700, 8 * GIB, used, 0) && !rule.tight);
    assert!(rule.step(3500, 8 * GIB, used, 0));
}

#[test]
fn a_ceiling_that_trembles_is_not_told_every_time() {
    let mut rule = Rule::default();
    rule.step(0, 8 * GIB, 5 * GIB, 0);
    for at in 1..20u64 {
        assert!(!rule.step(at * 200, 8 * GIB - 8 * MIB * (at % 3), 5 * GIB, 0));
    }
}

#[test]
fn it_runs_only_when_asked_for() {
    assert!(["1", " ON ", "true", "yes"].into_iter().all(|v| on(Some(v))));
    assert!(![None, Some(""), Some("0"), Some("off")].into_iter().any(on));
}
