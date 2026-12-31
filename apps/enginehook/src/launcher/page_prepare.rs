//! The preparation before play: what is in work and how far it is, what limits
//! its speed and how many processors it may use, the steps, Stop and Skip. The launcher's window and the small window of a direct
//! start ([`super::progress_window`]) both show this page.

use super::canvas::{Fit, Font, Rect};
use super::palette as p;
use super::scene::{BODY, Button, Id, STRONG, Scene, TITLE};
use super::words;
use crate::progress::load::{Limit, Load};
use crate::progress::{ALONE, Note, STEPS, Snapshot};

mod alone;

/// The least height the page needs.
pub(super) const HEIGHT: i32 = 478;

/// The width of the button that says why.
const WHY: i32 = 190;

const TITLE_TEXT: &str = "Preparing the game";
const LOADING: &str = "Loading the game";
const INTRO: &str = "The game's files and shaders are made ready for this PC. Only what needs it is done again.";
/// Before the first step the start waits for the driver, which reads its
/// shader cache: 28 to 50 s were seen with a cache of 11 GB.
const CHECKING: &str = "Loading: the graphics driver is starting. This can take up to a minute.";
const KEEPS: &str = "You can stop at any time: what is done is kept, and the next start continues from there.";
const SKIPPING: &str = "Skip starts the game now. The rest is compiled while you play: late objects and a lower frame rate.";
const STOPPING: &str = "Stopping: the item in hand is finished first. What is done is kept.";
const SKIPPED: &str = "Skipping the rest of this step.";

/// The line in place of [`INTRO`] while something is made again.
fn intro(note: Option<Note>) -> &'static str {
    match note {
        None => INTRO,
        Some(Note::Pieces) => "The converted archive pieces were damaged, so they are made again. Nothing for you to do.",
        Some(Note::Textures) => "The converted textures were damaged, so they are made again. Nothing for you to do.",
    }
}

/// What the page shows.
pub(super) struct Preparing<'a> {
    /// `None`: no step has begun.
    pub at: Option<&'a Snapshot>,
    pub stopping: bool,
    pub skipped: bool,
    pub load: Option<Load>,
    /// The number of processors the player gave it; `None`: automatic.
    pub chosen: Option<u16>,
    /// The player asked why it takes so long.
    pub why: bool,
}

/// The logical processors of this PC.
pub(super) fn processors() -> u16 {
    std::thread::available_parallelism().map_or(1, |n| n.get().min(256) as u16)
}

/// How much of the processor the work may use, as the page offers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Share {
    Quarter,
    Half,
    Automatic,
    All,
}

impl Share {
    pub const ALL: [Share; 4] = [Share::Quarter, Share::Half, Share::Automatic, Share::All];

    /// The setting it stands for on a PC with `logical` processors.
    pub fn threads(self, logical: u16) -> Option<u16> {
        match self {
            Share::Quarter => Some((logical / 4).max(1)),
            Share::Half => Some((logical / 2).max(1)),
            Share::Automatic => None,
            Share::All => Some(logical),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Share::Quarter => words::processors_quarter(),
            Share::Half => words::processors_half(),
            Share::Automatic => words::processors_automatic(),
            Share::All => words::processors_all(),
        }
    }
}

/// `n` with a space between thousands.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

fn elapsed(s: u64) -> String {
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// The units and the groups done, in words.
fn counts(at: &Snapshot) -> [String; 2] {
    let groups = (at.index + usize::from(at.total > 0 && at.done >= at.total)).min(at.count);
    let units = if at.total == 0 { "Getting ready".to_owned() } else { format!("{}: {} / {}", at.stage.unit, grouped(at.done), grouped(at.total)) };
    [units, format!("{}: {groups} / {}", at.stage.groups, at.count)]
}

/// The bar's part of `width`, by the units done of this group.
fn bar(at: &Snapshot, width: i32) -> i32 {
    if at.total == 0 { 0 } else { (u128::from(at.done.min(at.total)) * width as u128 / u128::from(at.total)) as i32 }
}

/// The piece that runs along the track while there is nothing to count: a
/// quarter of it, in from the left and out to the right.
fn segment(track: Rect, phase: u32) -> Rect {
    let len = track.w / 4;
    let from = (u64::from(phase) * 8 % (track.w + len) as u64) as i32 - len;
    // Never shorter than its own round ends, never out of the track.
    let w = ((from + len).min(track.w) - from.max(0)).max(track.h);
    Rect { x: track.x + from.clamp(0, track.w - w), w, ..track }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Done,
    Now,
    ToCome,
}

fn step(i: usize, now: usize) -> Step {
    match i.cmp(&now) {
        std::cmp::Ordering::Less => Step::Done,
        std::cmp::Ordering::Equal => Step::Now,
        std::cmp::Ordering::Greater => Step::ToCome,
    }
}

/// The page inside `area`, its buttons at the area's lower edge.
pub(super) fn build(view: &Preparing<'_>, s: &mut Scene, area: Rect) {
    if let Some(at) = view.at.filter(|at| at.step == ALONE) {
        alone::build(view, at, s, area);
        return buttons(view, s, area);
    }
    s.text(Rect::new(area.x, area.y, area.w - 180, 26), if view.at.is_some() { TITLE_TEXT } else { LOADING }, TITLE, Fit::Left, p::TEXT);
    introduce(view, intro(view.at.and_then(|at| at.note)), s, area);
    if let Some(at) = view.at {
        let time = Rect::new(area.right() - 180, area.y, 180, 26);
        s.text(time, format!("Elapsed: {}", elapsed(at.seconds)), BODY, Fit::Right, p::DIM);
        work(at, s, Rect::new(area.x, area.y + 78, area.w, 118));
        let rest = Rect::new(area.x, area.y + 204, area.w, 226);
        if view.why {
            why(s, rest);
        } else {
            speed(view, s, Rect { h: 104, ..rest });
            steps(at, s, Rect::new(rest.x, rest.y + 112, rest.w, 114));
        }
    } else {
        let card = Rect::new(area.x, area.y + 78, area.w, 48);
        s.card(card);
        s.waiting(Rect::new(card.x + 16, card.y + 12, card.w - 32, 24), CHECKING, p::DIM);
        if view.why {
            why(s, Rect::new(area.x, area.y + 204, area.w, 226));
        }
    }
    buttons(view, s, area);
}

/// The line under the title, and beside it the button that says why.
fn introduce(view: &Preparing<'_>, text: &'static str, s: &mut Scene, area: Rect) {
    s.text(Rect::new(area.x, area.y + 32, area.w - WHY - 16, 36), text, BODY, Fit::Wrap, p::DIM);
    let label = if view.why { words::button_close() } else { words::why_button() };
    s.button(Id::Why, Rect::new(area.right() - WHY, area.y + 34, WHY, 32), label, Button::Plain, true, true);
}

fn steps(at: &Snapshot, s: &mut Scene, card: Rect) {
    s.card(card);
    for (i, stage) in STEPS.iter().enumerate() {
        let row = Rect::new(card.x + 16, card.y + 7 + i as i32 * 25, card.w - 32, 25);
        let mark = Rect::new(row.x, row.y + 3, 18, 18);
        let (ink, word, font) = match step(i, at.step) {
            Step::Done => (p::GOOD, "Done", BODY),
            Step::Now => (p::ACCENT, "In work", STRONG),
            Step::ToCome => (p::OFF, "To come", BODY),
        };
        // The step in work keeps moving though its counts may stand still.
        let spins = s.phase.filter(|_| step(i, at.step) == Step::Now);
        if let Some(phase) = spins {
            s.spinner(mark, phase);
        } else {
            s.frame(mark, 9, 1, if ink == p::OFF { p::LINE } else { ink });
        }
        match step(i, at.step) {
            Step::Done => s.text(mark, "\u{2713}", Font { size: 12, bold: true }, Fit::Centre, ink),
            Step::Now if spins.is_none() => s.fill(mark.inset(5), 4, ink),
            Step::Now => {}
            Step::ToCome => {}
        }
        s.text(Rect::new(row.x + 30, row.y, row.w - 130, row.h), stage.name, font, Fit::Left, if ink == p::OFF { p::OFF } else { p::TEXT });
        s.text(Rect::new(row.right() - 100, row.y, 100, row.h), word, font, Fit::Right, ink);
    }
}

fn work(at: &Snapshot, s: &mut Scene, card: Rect) {
    s.card(card);
    let (x, w) = (card.x + 16, card.w - 32);
    s.text(Rect::new(x, card.y + 8, w, 24), at.stage.name, STRONG, Fit::Left, p::TEXT);
    s.text(Rect::new(x, card.y + 34, 80, 20), format!("{}:", at.stage.group), BODY, Fit::Left, p::DIM);
    s.text(Rect::new(x + 80, card.y + 34, w - 80, 20), at.name.as_str(), BODY, Fit::Path, p::TEXT);
    track(at, s, Rect::new(x, card.y + 63, w, 10));
    let [units, groups] = counts(at);
    s.text(Rect::new(x, card.y + 84, w - 160, 20), units, BODY, Fit::Left, p::TEXT);
    s.text(Rect::new(card.right() - 176, card.y + 84, 160, 20), groups, BODY, Fit::Right, p::DIM);
}

/// The bar on its track.
fn track(at: &Snapshot, s: &mut Scene, track: Rect) {
    s.fill(track, 5, p::RAISED);
    let done = bar(at, track.w);
    if let (0, Some(phase)) = (at.total, s.phase) {
        s.fill(segment(track, phase), 5, p::ACCENT);
        s.moving.push(track);
    } else if done > 0 {
        // Never shorter than its own round ends.
        s.fill(Rect { w: done.max(track.h), ..track }, 5, p::ACCENT);
    }
}

/// The answer to "why does it take so long", in place of the speed and the
/// steps: the work and its bar stay in sight.
fn why(s: &mut Scene, card: Rect) {
    s.card(card);
    let (x, w) = (card.x + 16, card.w - 32);
    s.text(Rect::new(x, card.y + 10, w, 24), words::why_title(), STRONG, Fit::Left, p::TEXT);
    let mut y = card.y + 38;
    for (text, h) in words::why_text().into_iter().zip([54, 36, 36, 36]) {
        s.text(Rect::new(x, y, w, h), text, BODY, Fit::Wrap, p::TEXT);
        y += h + 6;
    }
}

/// What limits the speed, and what can be done about it.
fn limit(load: &Load, logical: u16) -> (String, String) {
    let more = load.usable < u32::from(logical);
    let (what, then): (String, String) = match load.limit {
        Limit::Processor if more => (words::limited_by_processor().into(), words::limited_by_processor_more().into()),
        Limit::Processor => (words::limited_by_processor().into(), words::limited_by_processor_all().into()),
        Limit::Disk => (words::limited_by_disk(load.disk.and_then(|disk| disk.letter)), words::limited_by_disk_advice().into()),
        Limit::Memory(shaders) => (words::limited_by_memory().into(), words::limited_by_memory_advice(shaders)),
        Limit::Programs => (words::limited_by_programs().into(), words::limited_by_programs_advice().into()),
        Limit::Both => (words::limited_by_both().into(), words::limited_by_both_advice().into()),
        Limit::Other if load.disk.is_none() => (words::limited_by_other().into(), words::limited_by_other_unmeasured().into()),
        Limit::Other => (words::limited_by_other().into(), words::limited_by_other_advice().into()),
    };
    (what, then)
}

fn speed(view: &Preparing<'_>, s: &mut Scene, card: Rect) {
    s.card(card);
    let (x, w, logical) = (card.x + 16, card.w - 32, processors());
    s.text(Rect::new(x, card.y + 8, 140, 28), words::processors_title(), STRONG, Fit::Left, p::TEXT);
    let one = 92;
    let mut place = Rect::new(x + w - 4 * one - 3 * 6, card.y + 8, one, 28);
    // Two can stand for the same number on a small PC: the first is marked.
    let now = Share::ALL.into_iter().find(|share| share.threads(logical) == view.chosen);
    for share in Share::ALL {
        s.button(Id::Share(share), place, share.name(), if now == Some(share) { Button::Chosen } else { Button::Plain }, !view.stopping, true);
        if now == Some(share) {
            s.frame(place, 6, 1, p::ACCENT);
        }
        place.x += one + 6;
    }
    let Some(load) = &view.load else {
        return s.text(Rect::new(x, card.y + 42, w, 20), words::measuring(), BODY, Fit::Left, p::DIM);
    };
    let (what, then) = limit(load, logical);
    s.text(Rect::new(x, card.y + 41, w, 20), what, STRONG, Fit::Left, p::ACCENT);
    s.text(Rect::new(x, card.y + 60, w, 19), then, BODY, Fit::Left, p::DIM);
    let split = 200;
    s.text(Rect::new(x, card.y + 79, split, 19), words::processors_used(load.used, load.usable), BODY, Fit::Left, p::TEXT);
    let disk = load.disk.map_or_else(|| words::disk_not_measured().to_owned(), |disk| words::disk_used(disk.letter, disk.busy, disk.read, disk.written));
    s.text(Rect::new(x + split, card.y + 79, w - split, 19), disk, BODY, Fit::Right, p::TEXT);
}

fn buttons(view: &Preparing<'_>, s: &mut Scene, area: Rect) {
    let mut place = Rect::new(area.right() - 110, area.bottom() - 40, 110, 36);
    s.button(Id::Stop, place, "Stop", Button::Plain, !view.stopping, true);
    let skips = view.at.is_some_and(|at| at.stage.skip);
    if skips {
        place.x -= 118;
        s.button(Id::Skip, place, "Skip", Button::Plain, !view.stopping && !view.skipped, true);
    }
    let text = match (view.stopping, skips) {
        (true, _) => STOPPING,
        (false, true) if view.skipped => SKIPPED,
        (false, true) => SKIPPING,
        (false, false) if view.at.is_some_and(|at| at.step == ALONE) => words::repack_keeps(),
        (false, false) => KEEPS,
    };
    s.text(Rect::new(area.x, area.bottom() - 40, place.x - area.x - 16, 38), text, BODY, Fit::Wrap, p::DIM);
}

#[cfg(test)]
#[path = "page_prepare_tests.rs"]
pub(super) mod tests;
