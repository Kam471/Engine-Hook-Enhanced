//! The Achievements page of the menu: the total beside the button at the top, a
//! row for each achievement, and the focused one in words.

use enginehook_text::{m, t};

use super::{Area, Font, MenuView, ROW_RIGHT, Scene, Shape, Tone};
use crate::achievements::pictures::Picture;
use crate::achievements::{ALL, Achievement, MEDAL, Part, SCORE, Standing, total as total_of};

/// The columns of a row: the picture, the words, the state, the medal, the score.
const PICTURE: f32 = 46.0;
const WORDS: f32 = 60.0;
const SCORE_W: f32 = 50.0;
const MEDAL_W: f32 = MEDAL as f32 + 6.0;
const STATE_W: f32 = 230.0;
const STATE_END: f32 = ROW_RIGHT - 12.0 - SCORE_W - MEDAL_W - 14.0;
/// The bar of how far one is.
const TRACK_W: f32 = 120.0;

/// All of them together, beside the button.
pub(super) fn total(view: &MenuView<'_>, s: &mut Scene, area: Area) {
    let (text, tone) = match view.achievements {
        Some(kept) => {
            let (count, score) = total_of(kept);
            (m::f10_achievements_count(count, ALL.len(), score, SCORE).into(), Tone::Text)
        }
        None => (std::borrow::Cow::Borrowed(t::F10_ACHIEVEMENTS_NOT_KEPT.get()), Tone::Warn),
    };
    s.ending(ROW_RIGHT - 12.0, area.y + 25.0, 560.0, (Font::Strong, tone), text);
}

/// What is shown of one.
struct Shown<'a> {
    name: &'static str,
    about: &'static str,
    picture: Picture,
    standing: Option<&'a Standing>,
    unlocked: bool,
}

fn shown<'a>(view: &MenuView<'a>, known: &Achievement) -> Shown<'a> {
    let standing = view.achievements.and_then(|kept| kept.get(&known.id));
    let unlocked = standing.is_some_and(|s| s.unlocked.is_some());
    let covered = known.covered(unlocked, view.settings.show_hidden_achievements);
    let (name, about) = if covered { (t::ACHIEVEMENT_HIDDEN, t::ACHIEVEMENT_HIDDEN_ABOUT) } else { (known.name, known.about) };
    Shown { name: name.get(), about: about.get(), picture: known.picture(covered), standing, unlocked }
}

/// The day it was unlocked, or that it is not.
fn state(standing: Option<&Standing>) -> (String, Tone) {
    match standing {
        Some(Standing { unlocked: Some(day), found: true, .. }) => (m::f10_achievement_found(day.as_str()), Tone::Now),
        Some(Standing { unlocked: Some(day), .. }) => (m::f10_achievement_unlocked(day.as_str()), Tone::Now),
        Some(Standing { percent, .. }) if *percent > 0 => (format!("{percent}%"), Tone::Text),
        _ => (t::F10_ACHIEVEMENT_LOCKED.get().to_owned(), Tone::Off),
    }
}

fn medal(s: &mut Scene, x: f32, y: f32, side: f32, known: &Achievement) {
    let k = side / MEDAL as f32;
    for piece in known.grade.medal() {
        let tone = match piece.part {
            Part::Ribbon => Tone::Thumb,
            Part::Disc => Tone::Medal(known.grade),
            Part::Dot => Tone::MedalDot,
        };
        let area = Area::new(x + piece.x as f32 * k, y + piece.y as f32 * k, piece.w as f32 * k, piece.h as f32 * k);
        s.fill(area, piece.radius as f32 * k, tone);
    }
}

pub(super) fn row(view: &MenuView<'_>, s: &mut Scene, area: Area, at: usize) {
    let Some(known) = ALL.get(at) else { return };
    let Shown { name, about, picture, standing, unlocked } = shown(view, known);
    let left = area.x + 12.0;
    s.shapes.push(Shape::Picture { x: left + 4.0, y: area.y + 3.0, side: PICTURE, picture, faint: !unlocked });
    let room = STATE_END - STATE_W - 10.0 - left - WORDS;
    s.text(left + WORDS, area.y + 22.0, room, (Font::Strong, if unlocked { Tone::Text } else { Tone::Dim }), name);
    s.text(left + WORDS, area.y + 41.0, room, (Font::Small, Tone::Dim), about);
    let (text, tone) = state(standing);
    let percent = standing.filter(|s| !unlocked && s.percent > 0).map(|s| s.percent);
    s.ending(STATE_END, area.y + 31.0, STATE_W, (Font::Body, tone), text);
    if let Some(percent) = percent {
        let track = Area::new(STATE_END - 50.0 - TRACK_W, area.y + 24.0, TRACK_W, 4.0);
        s.fill(track, 2.0, Tone::Over);
        s.fill(Area { w: (TRACK_W * f32::from(percent.min(100)) / 100.0).max(track.h), ..track }, 2.0, Tone::Accent);
    }
    medal(s, ROW_RIGHT - 12.0 - SCORE_W - MEDAL_W, area.y + 17.0, MEDAL as f32, known);
    if known.score > 0 {
        s.ending(ROW_RIGHT - 12.0, area.y + 31.0, SCORE_W, (Font::Body, Tone::Dim), format!("{} G", known.score));
    }
}

/// The focused one in the card under the rows.
pub(super) fn detail(view: &MenuView<'_>, s: &mut Scene, card: Area, at: usize) {
    let Some(known) = ALL.get(at) else { return };
    let Shown { name, about, standing, .. } = shown(view, known);
    let (x, wide) = (card.x + 14.0, card.w - 28.0);
    s.text(x, card.y + 27.0, wide, (Font::Title, Tone::Text), name);
    s.text(x, card.y + 52.0, wide, (Font::Body, Tone::Text), about);
    let grade = known.grade.label().get();
    let grade = if known.score > 0 { format!("{grade} \u{B7} {} G", known.score) } else { grade.to_owned() };
    medal(s, x, card.y + 66.0, MEDAL as f32, known);
    s.text(x + 26.0, card.y + 80.0, 300.0, (Font::Body, Tone::Dim), grade);
    let (text, tone) = state(standing);
    s.ending(card.x + card.w - 14.0, card.y + 80.0, 400.0, (Font::Body, tone), text);
}
