//! What stands alone beside the preparation ([`crate::progress::ALONE`]): the converted
//! files packed again. One bar, the time left, the speed and, when asked, why it takes so
//! long; no steps.

use super::super::canvas::{Fit, Rect};
use super::super::palette as p;
use super::super::scene::{BODY, STRONG, Scene, TITLE};
use super::super::words;
use super::{Preparing, introduce, speed, track};
use crate::progress::{RECHECK, REPACK, Snapshot};

/// The time left is told after so many seconds of a stage: the speed is steady then.
const SETTLED: u64 = 20;

/// The minutes left at the speed so far, at least one; `None`: not known yet.
fn minutes_left(at: &Snapshot) -> Option<u64> {
    if at.seconds < SETTLED || at.done == 0 || at.total == 0 {
        return None;
    }
    let left = u128::from(at.seconds) * u128::from(at.total.saturating_sub(at.done)) / u128::from(at.done);
    Some((left as u64).div_ceil(60).max(1))
}

/// What is in work, in the player's words.
fn name(at: &Snapshot) -> &'static str {
    match at.stage.id {
        id if id == REPACK.id => words::repack_work(),
        id if id == RECHECK.id => words::repack_checking(),
        _ => words::repack_reclaiming(),
    }
}

pub(super) fn build(view: &Preparing<'_>, at: &Snapshot, s: &mut Scene, area: Rect) {
    s.text(Rect::new(area.x, area.y, area.w - 220, 26), words::repack_title(), TITLE, Fit::Left, p::TEXT);
    let left = minutes_left(at).map_or_else(|| words::repack_time_soon().to_owned(), words::repack_time_left);
    s.text(Rect::new(area.right() - 220, area.y, 220, 26), left, BODY, Fit::Right, p::DIM);
    introduce(view, words::repack_intro(), s, area);
    let card = Rect::new(area.x, area.y + 78, area.w, 96);
    s.card(card);
    let (x, w) = (card.x + 16, card.w - 32);
    s.text(Rect::new(x, card.y + 8, w, 24), name(at), STRONG, Fit::Left, p::TEXT);
    track(at, s, Rect::new(x, card.y + 42, w, 10));
    let units = if at.total == 0 { words::repack_getting_ready().to_owned() } else { words::repack_done(at.done, at.total) };
    s.text(Rect::new(x, card.y + 63, w, 20), units, BODY, Fit::Left, p::TEXT);
    let rest = Rect::new(area.x, card.bottom() + 8, area.w, 104);
    speed(view, s, rest);
    if view.why {
        why(s, Rect::new(area.x, rest.bottom() + 8, area.w, 136));
    }
}

/// The answer to "why does it take so long", under everything else: nothing makes room.
fn why(s: &mut Scene, card: Rect) {
    s.card(card);
    let (x, w) = (card.x + 16, card.w - 32);
    s.text(Rect::new(x, card.y + 6, w, 24), words::why_title(), STRONG, Fit::Left, p::TEXT);
    let [work, once] = words::repack_why();
    s.text(Rect::new(x, card.y + 32, w, 54), work, BODY, Fit::Wrap, p::TEXT);
    s.text(Rect::new(x, card.y + 92, w, 36), once, BODY, Fit::Wrap, p::TEXT);
}

#[cfg(test)]
mod tests {
    use super::super::super::canvas::{Canvas, px};
    use super::super::super::scene::{Hot, Id, Shape};
    use super::super::{HEIGHT, Preparing};
    use super::*;
    use crate::progress::{ALONE, COMPACT, Stage};

    fn at(stage: Stage, done: u64, seconds: u64) -> Snapshot {
        Snapshot { stage, step: ALONE, name: String::new(), index: 0, count: 1, done, total: 262_144, seconds, note: None }
    }

    /// The page in the small window, and its texts.
    fn drawn(at: &Snapshot, why: bool) -> (Scene, Vec<String>) {
        let mut s = Scene::new(Hot::default());
        let view = Preparing { at: Some(at), stopping: false, skipped: false, load: None, chosen: None, why };
        super::super::build(&view, &mut s, Rect::new(0, 0, 600, HEIGHT));
        let texts = s.shapes.iter().filter_map(|x| if let Shape::Text { text, .. } = x { Some(text.to_string()) } else { None }).collect();
        (s, texts)
    }

    #[test]
    fn the_time_left_follows_the_speed_so_far() {
        assert_eq!(minutes_left(&at(REPACK, 0, 90)), None);
        assert_eq!(minutes_left(&at(REPACK, 100, SETTLED - 1)), None, "too early to say");
        // A quarter in five minutes: three quarters in fifteen.
        assert_eq!(minutes_left(&at(REPACK, 65_536, 300)), Some(15));
        assert_eq!(minutes_left(&at(REPACK, 262_144, 1200)), Some(1), "the last file is still written");
    }

    /// No steps of the preparation, and not that the game waits for it.
    #[test]
    fn the_page_shows_one_work_and_no_steps() {
        for (stage, wanted) in [(REPACK, words::repack_work()), (RECHECK, words::repack_checking()), (COMPACT, words::repack_reclaiming())] {
            let at = at(stage, 65_536, 300);
            let (s, texts) = drawn(&at, false);
            assert!(s.find(Id::Stop).is_some_and(|b| b.enabled) && s.find(Id::Skip).is_none() && s.find(Id::Why).is_some());
            for wanted in [wanted, words::repack_title(), words::repack_keeps(), &words::repack_done(65_536, 262_144), &words::repack_time_left(15)] {
                assert!(texts.iter().any(|t| t == wanted), "{wanted}: {texts:?}");
            }
            assert!(!texts.iter().any(|t| t == "To come" || t.contains("Preparing")), "{texts:?}");
        }
    }

    /// Until the speed is known the page says that the time is worked out.
    #[test]
    fn the_time_left_shows_from_the_twentieth_second_of_a_stage() {
        for (seconds, wanted) in [(0, words::repack_time_soon().to_owned()), (SETTLED - 1, words::repack_time_soon().to_owned()), (SETTLED, words::repack_time_left(22))] {
            let at = at(REPACK, 4_000, seconds);
            let shown = drawn(&at, false).1;
            assert!(shown.contains(&wanted), "{seconds}: {shown:?}");
        }
    }

    #[test]
    fn the_answer_to_why_leaves_the_bar_the_stop_and_the_processors() {
        let at = at(REPACK, 65_536, 300);
        let (closed, before) = drawn(&at, false);
        assert!(before.iter().any(|t| t == words::why_button()) && !before.iter().any(|t| t == words::why_title()));
        let (open, shown) = drawn(&at, true);
        for wanted in [words::why_title(), words::button_close(), &words::repack_done(65_536, 262_144), words::processors_title()].into_iter().chain(words::repack_why()) {
            assert!(shown.iter().any(|t| t == wanted), "{wanted}: {shown:?}");
        }
        for id in [Id::Stop, Id::Why].into_iter().chain(super::super::Share::ALL.map(Id::Share)) {
            assert_eq!(open.find(id).map(|b| (b.shown, b.enabled)), closed.find(id).map(|b| (b.shown, b.enabled)), "{id:?}");
            assert!(open.find(id).is_some_and(|b| b.enabled));
        }
    }

    /// The narrow window of a direct start, in every language.
    #[test]
    fn no_text_is_cut_in_the_small_window() {
        for dpi in [96, 120, 144, 192] {
            let mut canvas = Canvas::new((8, 8), dpi).unwrap();
            for lang in enginehook_text::Lang::ALL {
                for (stage, seconds, why) in [(REPACK, 0, false), (REPACK, 9_000, true), (RECHECK, 300, false), (COMPACT, 300, false)] {
                    let scene = enginehook_text::in_language(lang, || drawn(&at(stage, 100, seconds), why).0);
                    for shape in &scene.shapes {
                        let Shape::Text { area, text, font, fit, .. } = shape else { continue };
                        let (w, h) = canvas.measure(text, *font, matches!(fit, Fit::Wrap).then_some(area.w));
                        assert!(w <= px(area.w, dpi) && h <= px(area.h, dpi) + 1, "{dpi} {lang:?}: {text}");
                    }
                }
            }
        }
    }
}
