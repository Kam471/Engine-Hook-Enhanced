//! The per-frame limit: the frame's time, and which group waits.

use super::*;

const GATE: usize = 0x88;

/// Jobs of the title's size, linked in order.
fn list(due: &[u32]) -> Vec<Box<[u64; 19]>> {
    let mut jobs: Vec<Box<[u64; 19]>> = due.iter().map(|&due| {
        let mut job = Box::new([0u64; 19]);
        job[GATE / 8] = u64::from(due) | 0xAAAA_0000_0000;
        job
    }).collect();
    for at in 1..jobs.len() {
        jobs[at - 1][0] = jobs[at].as_ptr() as u64;
    }
    jobs
}

fn due(jobs: &[Box<[u64; 19]>]) -> Vec<u32> {
    jobs.iter().map(|job| job[GATE / 8] as u32).collect()
}

fn run(jobs: &mut [Box<[u64; 19]>], frame: u32) -> Next {
    let head = jobs.first_mut().map_or(std::ptr::null_mut(), |job| job.as_mut_ptr().cast());
    // SAFETY: a local null-ended list of jobs.
    unsafe { put_off(head, GATE, frame) }
}

#[test]
fn a_frame_adds_its_groups_and_the_next_one_starts_from_nothing() {
    let spent = Spent::new();
    let us = Duration::from_micros;
    assert_eq!(spent.add(5, us(600)), us(600));
    assert_eq!(spent.add(5, us(500)), us(1100));
    assert_eq!(spent.add(6, us(200)), us(200));
    assert_eq!(spent.add(0, us(1)), us(1), "the title starts to count again");
    assert_eq!(spent.add(0, Duration::MAX), Duration::from_nanos(u64::MAX));
}

#[test]
fn only_the_next_group_is_put_off_and_only_by_one_frame() {
    let mut jobs = list(&[0, 0, 9]);
    assert_eq!(run(&mut jobs, 41), Next::PutOff(3));
    assert_eq!(due(&jobs), [42, 0, 9], "those behind wait by their place");
    assert_eq!(jobs[0][GATE / 8] >> 32, 0xAAAA, "the field beside it is not touched");
    // The title's test in the next frame, `frame < due`, lets it run.
    let mut jobs = list(&[42]);
    assert_eq!(run(&mut jobs, 42), Next::PutOff(1), "due now: it can be put off again after another group");
    assert_eq!(run(&mut [], 41), Next::Nothing);
}

#[test]
fn a_group_the_title_holds_keeps_its_frame() {
    let mut jobs = list(&[43, 0]);
    assert_eq!(run(&mut jobs, 41), Next::Held);
    assert_eq!(due(&jobs), [43, 0]);
}

#[test]
fn a_long_queue_is_not_made_longer() {
    let mut jobs = list(&[0; WAITING_MOST as usize]);
    assert_eq!(run(&mut jobs, 41), Next::Full);
    assert_eq!(due(&jobs), [0; WAITING_MOST as usize]);
    let mut jobs = list(&[0; WAITING_MOST as usize - 1]);
    assert_eq!(run(&mut jobs, 41), Next::PutOff(WAITING_MOST - 1));
}

/// In the game alone, and only past the limit.
#[test]
fn the_limit_works_in_the_game_and_never_while_it_loads() {
    let mut frame = Box::new(100u32);
    let jobs = list(&[0]);
    let head = Box::new(jobs[0].as_ptr() as usize);
    let f = Facts { frame: &raw mut *frame as usize, pending_head: &raw const *head as usize, gate: GATE, ..Facts::default() };
    // SAFETY: a field of the local job.
    let field = || unsafe { jobs[0].as_ptr().add(GATE / 8).cast::<u32>().read_volatile() };
    let long = || Instant::now().checked_sub(MOST * 2).expect("the clock is past two milliseconds");
    // SAFETY: local facts: the frame, the list's head and one job.
    let ran = |began| unsafe { ran(&f, began) };
    pacer::set_in_game(false);
    ran(long());
    assert_eq!(field(), 0, "a menu or the start of the title");
    pacer::set_in_game(true);
    pacer::set_loading_screens(true);
    ran(long());
    assert_eq!(field(), 0, "a loading screen");
    pacer::set_loading_screens(false);
    ran(long());
    assert_eq!(field(), 101);
    pacer::set_in_game(false);
}

/// With `everything` it does not look at the field, else it stops at the first
/// job not yet due.
fn drain(jobs: &mut Vec<Box<[u64; 19]>>, spent: &Spent, frame: u32, group: Duration, everything: bool) -> usize {
    let mut ran = 0;
    while let Some(first) = jobs.first() {
        if !everything && frame < first[GATE / 8] as u32 {
            break;
        }
        jobs.remove(0);
        ran += 1;
        if spent.add(frame, group) >= MOST {
            run(jobs, frame);
        }
    }
    ran
}

#[test]
fn the_titles_loop_runs_at_least_one_group_and_loses_none() {
    let (ms, spent) = (Duration::from_millis, Spent::new());
    let mut jobs = list(&[0; 6]);
    let ran: Vec<usize> = (10..17).map(|frame| drain(&mut jobs, &spent, frame, ms(2), false)).collect();
    assert_eq!(ran, [1, 1, 1, 1, 1, 1, 0]);
    // Short groups share a frame until the limit.
    let mut jobs = list(&[0; 6]);
    let ran: Vec<usize> = (20..23).map(|frame| drain(&mut jobs, &spent, frame, Duration::from_micros(300), false)).collect();
    assert_eq!(ran, [4, 2, 0]);
    // A queue that is too long shrinks to the limit at once.
    let mut jobs = list(&[0; 20]);
    assert_eq!(drain(&mut jobs, &spent, 30, ms(2), false), 21 - WAITING_MOST as usize);
    // A drain that takes everything leaves nothing behind.
    let mut jobs = list(&[0; 6]);
    assert_eq!(drain(&mut jobs, &spent, 40, ms(2), true), 6);
}
