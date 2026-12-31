use super::super::canvas::{Canvas, px};
use super::super::scene::{Hot, Shape};
use super::*;
use crate::progress::load::Disk;
use crate::progress::{CHECK, COMPACT, PIPELINES, TEXTURES};

fn at(done: u64, total: u64) -> Snapshot {
    Snapshot { stage: TEXTURES, step: 1, name: "x64a.rpf".into(), index: 1, count: 7, done, total, seconds: 3_725, note: None }
}

fn page<'a>(at: Option<&'a Snapshot>) -> Preparing<'a> {
    Preparing { at, stopping: false, skipped: false, load: None, chosen: None, why: false }
}

/// Every kind of figures the page can get.
pub(in super::super) fn loads() -> Vec<Load> {
    let logical = u32::from(processors());
    let disk = |letter, busy| Some(Disk { letter, busy, read: 12_345_000_000, written: 999_000_000 });
    let load = |usable, disk, limit| Load { used: usable * 10, usable, disk, limit };
    let mut all = vec![load(1, disk(Some('C'), 100), Limit::Processor), load(logical, disk(None, 7), Limit::Processor), load(256, None, Limit::Other)];
    all.extend([Limit::Disk, Limit::Memory(1), Limit::Memory(12), Limit::Programs, Limit::Both, Limit::Other].map(|limit| load(logical, disk(Some('W'), 100), limit)));
    all.push(load(logical, disk(None, 100), Limit::Disk));
    all
}

fn texts(view: &Preparing<'_>, area: Rect) -> Vec<String> {
    let mut s = Scene::new(Hot::default());
    build(view, &mut s, area);
    s.shapes.into_iter().filter_map(|x| if let Shape::Text { text, .. } = x { Some(text) } else { None }).collect()
}

const AREA: Rect = Rect::new(0, 0, 600, HEIGHT);

#[test]
fn the_counts_name_the_units_and_the_finished_groups() {
    assert_eq!(counts(&at(1_234, 1_155_714)), ["Items: 1 234 / 1 155 714", "Sources: 1 / 7"]);
    assert_eq!(counts(&at(5, 5))[1], "Sources: 2 / 7", "the last unit ends its group");
    assert_eq!(counts(&at(0, 0)), ["Getting ready", "Sources: 1 / 7"]);
    assert_eq!(counts(&Snapshot { index: 7, ..at(5, 5) })[1], "Sources: 7 / 7");
}

#[test]
fn the_bar_follows_the_units_and_never_leaves_its_track() {
    assert_eq!([bar(&at(0, 0), 500), bar(&at(1, 2), 500), bar(&at(9, 2), 500)], [0, 250, 500]);
    assert_eq!(bar(&at(u64::MAX - 1, u64::MAX), 500), 499);
}

#[test]
fn the_page_says_which_steps_are_done_and_which_are_to_come() {
    let now = at(1, 2);
    let shown = texts(&page(Some(&now)), AREA);
    for wanted in ["Done", "In work", "To come", "Source:", "x64a.rpf", "Elapsed: 01:02:05", KEEPS] {
        assert!(shown.iter().any(|t| t == wanted), "{wanted}: {shown:?}");
    }
    assert_eq!(shown.iter().filter(|t| *t == "To come").count(), 2);
    // A compaction shows under the step it follows.
    let compact = Snapshot { stage: COMPACT, ..now };
    let shown = texts(&page(Some(&compact)), AREA);
    assert!(shown.iter().any(|t| t == "Reclaiming disk space") && shown.iter().filter(|t| *t == "Done").count() == 1);
}

#[test]
fn a_store_that_is_only_checked_is_said_to_be_checked() {
    let check = Snapshot { stage: CHECK, step: 0, ..at(0, 0) };
    let shown = texts(&page(Some(&check)), AREA);
    assert!(shown.iter().any(|t| t == "Checking the archive pieces") && shown.iter().any(|t| t == "x64a.rpf"), "{shown:?}");
    assert!(!shown.iter().any(|t| t == "Done" || t.to_lowercase().contains("convert")), "{shown:?}");
}

#[test]
fn before_the_first_step_nothing_is_claimed() {
    let shown = texts(&page(None), AREA);
    assert!(shown.iter().any(|t| t == CHECKING) && shown.iter().any(|t| t == LOADING));
    assert!(!shown.iter().any(|t| t.contains("Elapsed") || t == "Skip" || t == TITLE_TEXT));
}

fn animated(at: Option<&Snapshot>, phase: Option<u32>) -> Scene {
    let mut s = Scene::new(Hot::default());
    s.phase = phase;
    build(&page(at), &mut s, AREA);
    s
}

/// What a scene draws, to compare two of them.
fn drawn(s: &Scene) -> Vec<String> {
    s.shapes
        .iter()
        .map(|x| match x {
            Shape::Fill { area, colour, .. } => format!("fill {area:?} {colour:x}"),
            Shape::Frame { area, colour, .. } => format!("frame {area:?} {colour:x}"),
            Shape::Text { area, text, .. } => format!("text {area:?} {text}"),
            Shape::Arc { area, head, .. } => format!("arc {area:?} {head}"),
            _ => "other".into(),
        })
        .collect()
}

#[test]
fn every_wait_moves_with_the_phase_and_stands_without_one() {
    let (ready, counting) = (at(0, 0), at(1, 2));
    // Before the first step, getting ready, counting: the spinner, then the
    // spinner and the bar, then the spinner alone.
    for (at, moving) in [(None, 1), (Some(&ready), 2), (Some(&counting), 1)] {
        let still = animated(at, None);
        assert!(still.moving.is_empty());
        let (first, next) = (animated(at, Some(0)), animated(at, Some(1)));
        assert_eq!(first.moving.len(), moving);
        assert_ne!(drawn(&first), drawn(&next));
        assert_eq!(drawn(&next), drawn(&animated(at, Some(1))), "the same phase, the same picture");
        // Only the places named as moving differ between two frames.
        for (a, b) in first.shapes.iter().zip(&next.shapes) {
            let (Shape::Fill { area, colour, .. }, Shape::Fill { area: other, colour: then, .. }) = (a, b) else { continue };
            if (area, colour) != (other, then) {
                let inside = |r: &Rect| first.moving.iter().any(|m| r.x >= m.x && r.right() <= m.right() && r.y >= m.y && r.bottom() <= m.bottom());
                assert!(inside(area) && inside(other), "{area:?} {other:?}");
            }
        }
    }
}

#[test]
fn the_running_piece_stays_in_its_track_and_comes_round() {
    let track = Rect::new(16, 0, 560, 10);
    let pieces: Vec<Rect> = (0..400).map(|phase| segment(track, phase)).collect();
    assert!(pieces.iter().all(|p| p.x >= track.x && p.right() <= track.right() && p.w >= track.h));
    assert!(pieces.iter().any(|p| p.x == track.x) && pieces.iter().any(|p| p.right() == track.right()));
    assert_eq!(segment(track, u32::MAX).h, 10);
}

#[test]
fn what_limits_the_speed_is_said_only_once_it_was_measured() {
    let now = at(1, 2);
    let shown = texts(&page(Some(&now)), AREA);
    assert!(shown.iter().any(|t| t == words::measuring()) && !shown.iter().any(|t| t.contains("limits the speed now") || t.contains("busy")), "{shown:?}");
    let load = Load { used: 41, usable: u32::from(processors()), disk: Some(Disk { letter: Some('D'), busy: 97, read: 182_000_000, written: 1_250_000_000 }), limit: Limit::Disk };
    let shown = texts(&Preparing { load: Some(load), ..page(Some(&now)) }, AREA);
    for wanted in ["Disk D limits the speed now", "Disk D: 97% busy, reads 182 MB/s, writes 1.2 GB/s"] {
        assert!(shown.iter().any(|t| t == wanted), "{wanted}: {shown:?}");
    }
    assert!(shown.iter().any(|t| t.starts_with("Processor: 4.1 of ")), "{shown:?}");
}

/// More of the processor is offered only where there is more.
#[test]
fn more_of_the_processor_is_advised_only_where_there_is_more() {
    let load = |usable| Load { used: 0, usable, disk: None, limit: Limit::Processor };
    assert_eq!(limit(&load(8), 16).1, words::limited_by_processor_more());
    assert_eq!(limit(&load(16), 16).1, words::limited_by_processor_all());
}

#[test]
fn the_shares_are_numbers_of_the_setting() {
    let of = |logical| Share::ALL.map(|share| share.threads(logical));
    assert_eq!(of(16), [Some(4), Some(8), None, Some(16)]);
    assert_eq!(of(1), [Some(1), Some(1), None, Some(1)], "never none at all");
}

#[test]
fn the_answer_to_why_leaves_the_work_and_its_bar_in_sight() {
    let now = at(1, 2);
    let shown = texts(&Preparing { why: true, ..page(Some(&now)) }, AREA);
    for wanted in [words::why_title(), words::button_close(), "x64a.rpf", "Elapsed: 01:02:05"].into_iter().chain(words::why_text()) {
        assert!(shown.iter().any(|t| t == wanted), "{wanted}: {shown:?}");
    }
    assert!(!shown.iter().any(|t| t == words::processors_title() || t == "To come"), "{shown:?}");
}

/// The page in the narrow window of a direct start, at its least height.
#[test]
fn no_text_is_cut_in_the_small_window() {
    let pipelines = Snapshot { stage: PIPELINES, step: 3, ..at(155_713, 155_714) };
    for dpi in [96, 120, 144, 192] {
        let mut canvas = Canvas::new((8, 8), dpi).unwrap();
        let mut views = vec![(None, false, false, None, false), (Some(&pipelines), false, true, None, false), (Some(&pipelines), true, false, None, false)];
        views.extend([(None, false, false, None, true), (Some(&pipelines), false, false, None, true)]);
        views.extend(loads().into_iter().map(|load| (Some(&pipelines), false, false, Some(load), false)));
        for (at, stopping, skipped, load, why) in views {
            let mut s = Scene::new(Hot::default());
            build(&Preparing { stopping, skipped, load, why, ..page(at) }, &mut s, AREA);
            for shape in &s.shapes {
                let Shape::Text { area, text, font, fit, .. } = shape else { continue };
                let (w, h) = canvas.measure(text, *font, matches!(fit, Fit::Wrap).then_some(area.w));
                assert!(w <= px(area.w, dpi) && h <= px(area.h, dpi) + 1, "{dpi}: {text}");
                assert!(area.bottom() <= HEIGHT && area.right() <= 600, "{text}");
            }
        }
    }
}
