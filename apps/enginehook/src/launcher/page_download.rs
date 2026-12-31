//! The page while files of a card's maker come: a card for each maker with its
//! bar, and what to do when they do not. It stands in place of every other
//! page, so nothing can be changed meanwhile.

use super::canvas::{Fit, Rect};
use super::downloads::Download;
use super::palette as p;
use super::scene::{BODY, Button, Id, STRONG, Scene, TITLE};
use super::words;

const CARD: i32 = 104;

fn megabytes(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / f64::from(1 << 20))
}

pub(super) fn build(download: &Download, s: &mut Scene, area: Rect) {
    let failure = download.failure();
    s.text(Rect::new(area.x, area.y, area.w, 26), words::download_title(failure.is_some()), TITLE, Fit::Left, p::TEXT);
    s.text(Rect::new(area.x, area.y + 32, area.w, 40), words::download_intro(), BODY, Fit::Wrap, p::DIM);
    let done = download.done();
    let mut y = area.y + 84;
    for (i, &maker) in download.makers.iter().enumerate() {
        let card = Rect::new(area.x, y, area.w, CARD);
        y += CARD + 12;
        s.card(card);
        let (x, w) = (card.x + 16, card.w - 32);
        let name = Rect::new(x, card.y + 12, w, 24);
        let track = Rect::new(x, card.y + 46, w, 10);
        let under = Rect::new(x, card.y + 68, w, 24);
        s.fill(track, 5, p::RAISED);
        if i < done {
            s.state(name, words::download_what(maker), p::GOOD);
            s.fill(track, 5, p::GOOD);
            s.text(under, "Done", BODY, Fit::Left, p::GOOD);
            continue;
        }
        if i > done {
            s.text(name, words::download_what(maker), STRONG, Fit::Left, p::DIM);
            s.text(under, "To come", BODY, Fit::Left, p::OFF);
            continue;
        }
        if let Some(why) = &failure {
            s.state(name, words::download_what(maker), p::ERROR);
            s.text(Rect::new(x, card.y + 62, w, 38), why.as_str(), BODY, Fit::Wrap, p::ERROR);
            continue;
        }
        s.waiting(name, words::download_what(maker), p::TEXT);
        let Some(at) = download.at() else {
            s.text(under, "Connecting", BODY, Fit::Left, p::DIM);
            continue;
        };
        let here = (u128::from(at.done.min(at.total)) * track.w as u128 / u128::from(at.total.max(1))) as i32;
        if here > 0 {
            // Never shorter than its own round ends.
            s.fill(Rect { w: here.max(track.h), ..track }, 5, p::ACCENT);
        }
        s.text(Rect { w: w - 200, ..under }, format!("File {} of {}: {}", at.number, at.of, at.name), BODY, Fit::Left, p::TEXT);
        s.text(Rect::new(card.right() - 216, under.y, 200, under.h), format!("{} of {} MB", megabytes(at.done), megabytes(at.total)), BODY, Fit::Right, p::DIM);
    }
    let mut place = Rect::new(area.right() - 120, area.bottom() - 40, 120, 36);
    if failure.is_some() {
        s.button(Id::AgainDownload, place, "Try again", Button::Main, true, true);
        place.x -= 128;
    }
    s.button(Id::LeaveDownload, place, if failure.is_some() { "Go back" } else { "Cancel" }, Button::Plain, true, true);
    let text = if failure.is_some() { words::download_leaves(download.starts()) } else { words::download_goes_on(download.starts()) };
    s.text(Rect::new(area.x, area.bottom() - 40, place.x - area.x - 16, 38), text, BODY, Fit::Wrap, p::DIM);
}
