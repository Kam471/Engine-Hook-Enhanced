//! The page: every achievement with its name, what to do for it, its grade and
//! its score, two in a row, in a list that scrolls. The keyboard and a pad go
//! from one to the next. A hidden one is covered until it is unlocked; a button
//! shows them all, after a question.

use enginehook_hle::modules::achievements::store::Progress;
use enginehook_settings::achievements::{ALL, Achievement, Grade, MEDAL, Part, SCORE};
use enginehook_text::t;

use super::super::app::App;
use super::super::canvas::{Fit, Rect};
use super::super::page_settings::scroll_bar;
use super::super::palette as p;
use super::super::scene::{BODY, Button, HEAD, Id, SMALL, STRONG, Scene, Shape, Sign, Way};
use super::super::words as shared;
use super::{Achievements, Press, words};

const COLUMNS: usize = 2;
const GAP: i32 = 8;
const HEADLINE: i32 = 36;
const NOTE: i32 = 38;
/// The medals' line and its button.
const BAR: i32 = 34;
/// A tile: its picture over its medal and score, and beside them its name, two lines of
/// what to do, its state.
const TILE: i32 = 96;
/// The room of the picture, and where what stands beside it starts.
const SIGN: i32 = 56;
const WORDS: i32 = 78;

/// The tile beside number `at` that way, if there is one.
pub(in super::super) fn beside(at: usize, way: Way) -> Option<usize> {
    let left = at % COLUMNS == 0;
    let next = match way {
        Way::Up => at.checked_sub(COLUMNS)?,
        Way::Down => at + COLUMNS,
        Way::Left if left => return None,
        Way::Left => at - 1,
        Way::Right if !left => return None,
        Way::Right => at + 1,
    };
    (next < ALL.len()).then_some(next)
}

/// Where the keyboard comes in from the rail.
pub(in super::super) fn first(kept: &Achievements) -> Id {
    Id::Achievements(if kept.asks { Press::Keep } else { Press::Tile(0) })
}

/// What the keyboard or a pad does there.
pub(in super::super) fn hints(press: Press) -> Vec<(Sign, &'static str)> {
    let accept = (!matches!(press, Press::Tile(_))).then_some((Sign::Accept, shared::hint_choose()));
    [(Sign::Move, shared::hint_move())].into_iter().chain(accept).chain([(Sign::Back, shared::hint_back())]).collect()
}

/// `press`; answers where the keyboard goes on from.
pub(in super::super) fn act(app: &mut App, press: Press) -> Press {
    let shown = app.settings_or_default().show_hidden_achievements;
    match press {
        Press::Tile(_) => return press,
        Press::Hidden if !shown => {
            app.achievements.asks = true;
            // The safe answer first.
            return Press::Keep;
        }
        Press::Hidden => app.change(|s| s.show_hidden_achievements = false),
        Press::Show => app.change(|s| s.show_hidden_achievements = true),
        Press::Keep => {}
    }
    app.achievements.asks = false;
    Press::Hidden
}

pub(in super::super) fn build(app: &App, scroll: i32, s: &mut Scene, area: Rect) {
    let kept = &app.achievements;
    s.text(Rect::new(area.x, area.y, area.w - 340, HEADLINE), words::rail(), HEAD, Fit::Left, p::TEXT);
    let count = Rect::new(area.right() - 340, area.y, 340, HEADLINE);
    s.text(count, words::count((kept.unlocked(), ALL.len()), (kept.score(), SCORE)), STRONG, Fit::Right, p::TEXT);
    if kept.asks {
        return ask(s, Rect::new(area.x, area.y + HEADLINE + 20, area.w, 176));
    }
    let note = Rect::new(area.x, area.y + HEADLINE + 6, area.w, NOTE);
    match app.config.as_ref().err().or(kept.fault.as_ref()) {
        Some(fault) => s.text(note, fault.as_str(), BODY, Fit::Wrap, p::WARNING),
        None => s.text(note, words::about(), BODY, Fit::Wrap, p::DIM),
    }
    let shown = app.settings_or_default().show_hidden_achievements;
    let bar = Rect::new(area.x, note.bottom() + 8, area.w, BAR);
    for (at, grade) in Grade::ALL.into_iter().enumerate() {
        let place = Rect::new(bar.x + at as i32 * 124, bar.y + (BAR - MEDAL) / 2, 118, MEDAL);
        medal(s, Rect { w: MEDAL, ..place }, grade);
        let (has, all) = kept.of(grade);
        s.text(Rect::new(place.x + MEDAL + 6, place.y, place.w - MEDAL - 6, MEDAL), words::grade(grade, has, all), SMALL, Fit::Left, p::DIM);
    }
    let button = Rect::new(bar.right() - 190, bar.y, 190, BAR);
    s.button(Id::Achievements(Press::Hidden), button, if shown { words::cover() } else { words::show() }, Button::Plain, app.settings.is_ok() && app.config.is_ok(), true);
    let top = bar.bottom() + 12;
    let list = Rect::new(area.x, top, area.w, area.bottom() - top);
    s.clip(Some(list));
    // The scroll bar has the last units of the width to itself.
    let w = (list.w - 16 - (COLUMNS as i32 - 1) * GAP) / COLUMNS as i32;
    for (at, known) in ALL.iter().enumerate() {
        let (column, row) = ((at % COLUMNS) as i32, (at / COLUMNS) as i32);
        let place = Rect::new(list.x + column * (w + GAP), list.y - scroll + row * (TILE + GAP), w, TILE);
        tile(s, place, at, known, kept.entries.get(&known.id), shown);
    }
    let height = ALL.len().div_ceil(COLUMNS) as i32 * (TILE + GAP) - GAP;
    s.clip(None);
    s.list = Some((list, height));
    scroll_bar(s, list, height, scroll);
}

/// The question, in place of the list.
fn ask(s: &mut Scene, card: Rect) {
    s.card(card);
    s.frame(card, 8, 1, p::WARNING);
    let (x, w) = (card.x + 24, card.w - 48);
    s.state(Rect::new(x, card.y + 18, w, 24), words::ask(), p::WARNING);
    s.text(Rect::new(x, card.y + 56, w, 40), words::ask_about(), BODY, Fit::Wrap, p::TEXT);
    let button = |x: i32| Rect::new(x, card.bottom() - 50, 200, 34);
    s.button(Id::Achievements(Press::Show), button(x), words::show_all(), Button::Plain, true, true);
    s.button(Id::Achievements(Press::Keep), button(card.right() - 224), words::keep(), Button::Main, true, true);
}

/// The medal of a grade in a square of [`MEDAL`].
fn medal(s: &mut Scene, area: Rect, grade: Grade) {
    for piece in grade.medal() {
        let place = Rect::new(area.x + piece.x, area.y + piece.y, piece.w, piece.h);
        let colour = match piece.part {
            Part::Ribbon => p::LINE,
            Part::Disc => grade.colour(),
            Part::Dot => p::ON_ACCENT,
        };
        s.fill(place, piece.radius, colour);
    }
}

fn tile(s: &mut Scene, area: Rect, at: usize, known: &Achievement, progress: Option<&Progress>, shown: bool) {
    let id = Id::Achievements(Press::Tile(at));
    s.card(area);
    s.target(id, area, true, true);
    let sign = Rect::new(area.x + 10, area.y + 8, SIGN, SIGN);
    let unlocked = progress.is_some_and(|p| p.unlocked.is_some());
    let covered = known.covered(unlocked, shown);
    s.shapes.push(Shape::Picture { area: sign, picture: known.picture(covered), faint: !unlocked });
    medal(s, Rect::new(sign.x, area.y + 70, MEDAL, MEDAL), known.grade);
    if known.score > 0 {
        s.text(Rect::new(sign.x + MEDAL + 3, area.y + 70, SIGN - MEDAL + 5, 18), words::score(known.score), SMALL, Fit::Left, p::DIM);
    }
    let (name, about) = if covered { (t::ACHIEVEMENT_HIDDEN, t::ACHIEVEMENT_HIDDEN_ABOUT) } else { (known.name, known.about) };
    let (x, w) = (area.x + WORDS, area.w - WORDS - 14);
    let state = Rect::new(x, area.y + 70, w, 18);
    let ink = match progress {
        Some(Progress { unlocked: Some(when), found, .. }) => {
            s.text(Rect::new(x, state.y - 2, 16, 22), "\u{2713}", STRONG, Fit::Left, p::GOOD);
            s.text(Rect::new(x + 18, state.y, w - 18, state.h), words::since(&crate::unlocked::day(*when), *found), SMALL, Fit::Left, p::GOOD);
            p::TEXT
        }
        Some(Progress { percent, .. }) => {
            s.text(Rect { w: 40, ..state }, words::percent(*percent), SMALL, Fit::Left, p::DIM);
            let track = Rect::new(x + 44, state.y + 7, w - 44, 4);
            s.fill(track, 2, p::RAISED);
            s.fill(Rect { w: (track.w * i32::from(*percent) / 100).max(track.h), ..track }, 2, p::ACCENT);
            p::TEXT
        }
        None => {
            s.text(state, words::locked(), SMALL, Fit::Left, p::OFF);
            p::DIM
        }
    };
    s.text(Rect::new(x, area.y + 9, w, 20), name.of(words::LANGUAGE), STRONG, Fit::Left, ink);
    s.text(Rect::new(x, area.y + 31, w, 36), about.of(words::LANGUAGE), SMALL, Fit::Wrap, p::DIM);
    s.ring(id, area.inset(3), 6);
}

#[cfg(test)]
mod tests {
    use super::{ALL, Way, beside};

    #[test]
    fn every_tile_is_reached_and_the_list_has_ends() {
        let mut at = 0;
        for next in [1, 3, 5] {
            at = beside(at, if next == 1 { Way::Right } else { Way::Down }).unwrap();
            assert_eq!(at, next);
        }
        assert_eq!((beside(0, Way::Up), beside(1, Way::Up), beside(0, Way::Left), beside(1, Way::Right)), (None, None, None, None));
        let last = ALL.len() - 1;
        assert_eq!((beside(last, Way::Down), beside(last, Way::Right), beside(last - 1, Way::Down)), (None, None, None), "an odd count: the last one is alone in its row");
        assert_eq!(beside(last, Way::Up), Some(last - 2));
    }
}
