//! The Mods page as data: the list with a switch for each mod, what is said
//! about the folder, and what to do when there is none.

use super::super::app::App;
use super::super::canvas::{Fit, Rect};
use super::super::page_settings::scroll_bar;
use super::super::palette as p;
use super::super::scene::{BODY, Button, HEAD, Id, SMALL, STRONG, Scene, Sign};
use super::super::words as shared;
use super::{Code, Mods, Press, Row, Seen, Standing, code, words};

/// A line of small text, with the unit it takes more at some scales.
pub(super) const LINE: i32 = 17;
pub(super) const SWITCH: i32 = 100;

/// About how wide a letter of the small text is, in tenths of a unit; rather
/// too much than too little.
fn letter(c: char) -> i32 {
    match c {
        ' ' => 36,
        'i' | 'j' | 'l' | 't' | 'f' | 'r' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' | '(' | ')' => 48,
        'm' | 'w' | 'M' | 'W' | '@' | '%' => 118,
        'A'..='Z' => 88,
        c if c >= '\u{1100}' => 135,
        _ => 72,
    }
}

/// `text` cut to a line of `width` in a type `size` tenths as large as the
/// small one: names are of any length.
pub(super) fn cut(text: &str, width: i32, size: i32) -> String {
    let most = width * 100 / size;
    let mut used = 0;
    let end = text.char_indices().find(|(_, c)| {
        used += letter(*c);
        used > most - letter('m')
    });
    match end {
        Some((at, _)) if text.chars().map(letter).sum::<i32>() > most => format!("{}\u{2026}", text[..at].trim_end()),
        _ => text.to_owned(),
    }
}

/// The lines `text` surely fits in at a width of `width`. The names in it are
/// of any length: one longer than a line is broken where the line ends.
pub(super) fn lines(text: &str, width: i32) -> i32 {
    let most = width * 10;
    let (mut lines, mut used) = (1, 0);
    for word in text.split(' ') {
        let long: i32 = word.chars().map(letter).sum();
        let gap = if used > 0 { letter(' ') } else { 0 };
        if used + gap + long <= most {
            used += gap + long;
            continue;
        }
        lines += i32::from(used > 0) + long / most;
        used = long % most;
    }
    lines
}

/// What the keyboard or a pad does on a control of the page.
pub(in super::super) fn hints(mods: &Mods, press: Press) -> Vec<(Sign, &'static str)> {
    let accept = match press {
        Press::Row(at) | Press::Switch(at) => {
            let switches = mods.seen.as_ref().and_then(|seen| seen.rows.get(at)).is_some_and(|row| row.on.is_some());
            switches.then_some(shared::hint_switch())
        }
        Press::Code(Code::All | Code::AllSwitch) => Some(shared::hint_switch()),
        Press::Code(Code::File(at) | Code::FileSwitch(at)) => mods.seen.as_ref().is_some_and(|seen| seen.code.can_switch(at)).then_some(shared::hint_switch()),
        Press::OpenFolder | Press::TurnOn | Press::Code(Code::No | Code::Yes) => Some(shared::hint_choose()),
    };
    let accept = accept.map(|words| (Sign::Accept, words));
    [(Sign::Move, shared::hint_move())].into_iter().chain(accept).chain([(Sign::Back, shared::hint_back())]).collect()
}

/// Where the keyboard comes in from the rail.
pub(in super::super) fn first(scene: &Scene) -> Option<Id> {
    let wished = [Press::Code(Code::No), Press::TurnOn, Press::Row(0), Press::Code(Code::All), Press::OpenFolder];
    wished.map(Id::Mods).into_iter().find(|id| scene.find(*id).is_some_and(|t| t.enabled))
}

pub(in super::super) fn build(app: &App, scroll: i32, s: &mut Scene, area: Rect) {
    if let Some(question) = &app.mods.question {
        return code::ask(question, s, area);
    }
    let button = Rect::new(area.right() - 170, area.y + 1, 170, 34);
    s.text(Rect::new(area.x, area.y, area.w - 190, 36), words::title(), HEAD, Fit::Left, p::TEXT);
    s.text(Rect::new(area.x, area.y + 40, area.w, 20), words::note(), BODY, Fit::Left, p::DIM);
    s.button(Id::Mods(Press::OpenFolder), button, words::open_folder(), Button::Plain, app.config.is_ok(), true);
    let mut list = Rect::new(area.x, area.y + 72, area.w, area.h - 40 - 72);
    let line = Rect::new(list.x + 16, list.y + 14, list.w - 32, 24);
    let seen = match (&app.config, &app.mods.seen) {
        (Ok(_), Some(seen)) => seen,
        (Ok(_), None) => {
            s.card(list);
            return s.waiting(line, words::reading(), p::DIM);
        }
        (Err(_), _) => {
            s.card(list);
            return s.state(line, words::no_folders(), p::ERROR);
        }
    };
    if seen.held {
        let height = held(s, list);
        (list.y, list.h) = (list.y + height + 12, list.h - height - 12);
    }
    s.card(list);
    rows(seen, scroll, s, list);
    footer(app, seen, s, Rect::new(area.x, area.bottom() - 36, area.w, 36));
}

/// Every mod is off after a game that did not end in order. The height comes back.
fn held(s: &mut Scene, at: Rect) -> i32 {
    let text = words::held();
    let count = lines(text, at.w - 32);
    let area = Rect { h: 44 + LINE * count + 14, ..at };
    s.card(area);
    s.frame(area, 8, 1, p::WARNING);
    s.state(Rect::new(area.x + 16, area.y + 12, area.w - 32 - 180, 24), words::held_title(), p::WARNING);
    s.button(Id::Mods(Press::TurnOn), Rect::new(area.right() - 186, area.y + 8, 170, 30), words::turn_on_again(), Button::Plain, true, true);
    s.text(Rect::new(area.x + 16, area.y + 44, area.w - 32, LINE * count + 2), text, SMALL, Fit::Wrap, p::TEXT);
    area.h
}

fn rows(seen: &Seen, scroll: i32, s: &mut Scene, list: Rect) {
    let area = list.inset(4);
    s.clip(Some(area));
    let (x, w) = (area.x + 14, area.w - 12 - 28);
    let mut y = area.y - scroll;
    for note in &seen.notes {
        let count = lines(note, w);
        s.text(Rect::new(x, y + 8, w, LINE * count + 2), note.as_str(), SMALL, Fit::Wrap, p::WARNING);
        y += LINE * count + 12;
    }
    if seen.rows.is_empty() {
        let count = lines(words::empty_how(), w);
        s.text(Rect::new(x, y + 10, w, 22), words::empty(), STRONG, Fit::Left, p::TEXT);
        s.text(Rect::new(x, y + 36, w, LINE * count + 2), words::empty_how(), SMALL, Fit::Wrap, p::DIM);
        y += 36 + LINE * count + 12;
    }
    for (at, row) in seen.rows.iter().enumerate() {
        if y > area.y - scroll {
            s.fill(Rect::new(area.x + 12, y, area.w - 36, 1), 0, p::RAISED);
        }
        y = a_row(s, at, row, Rect::new(area.x, y, area.w - 12, 0));
    }
    y = code::rows(&seen.code, s, Rect::new(area.x, y, area.w - 12, 0));
    let height = y + scroll - area.y;
    s.clip(None);
    s.list = Some((area, height));
    scroll_bar(s, area, height, scroll);
}

/// One mod, from the top of `at` on; where it ends comes back.
fn a_row(s: &mut Scene, index: usize, row: &Row, at: Rect) -> i32 {
    let (x, y, w) = (at.x + 14, at.y, at.w - 14 - SWITCH - 32);
    let counts: Vec<i32> = row.reasons.iter().map(|why| lines(why, w)).collect();
    let area = Rect { h: 74 + counts.iter().map(|count| LINE * count + 3).sum::<i32>() + 10, ..at };
    s.target(Id::Mods(Press::Row(index)), area, true, true);
    let ink = if row.standing == Standing::Off { p::DIM } else { p::TEXT };
    s.text(Rect::new(x, y + 11, w, 20), cut(&row.name, w, 13), STRONG, Fit::Left, ink);
    s.text(Rect::new(x, y + 32, w, 18), cut(&row.details, w, 10), SMALL, Fit::Left, p::DIM);
    let colour = match row.standing {
        Standing::Used => p::GOOD,
        Standing::Off => p::DIM,
        Standing::LeftOut => p::WARNING,
    };
    s.text(Rect::new(x, y + 51, w, 20), row.state.as_str(), BODY, Fit::Left, colour);
    let mut below = y + 74;
    for (why, count) in row.reasons.iter().zip(&counts) {
        s.text(Rect::new(x, below, w, LINE * count + 2), why.as_str(), SMALL, Fit::Wrap, p::DIM);
        below += LINE * count + 3;
    }
    if let Some(on) = row.on {
        s.switch(Id::Mods(Press::Switch(index)), Rect::new(area.right() - SWITCH - 12, y + 13, SWITCH, 32), on, true);
    }
    s.ring(Id::Mods(Press::Row(index)), area.inset(5), 6);
    area.bottom()
}

fn footer(app: &App, seen: &Seen, s: &mut Scene, area: Rect) {
    let (text, colour) = match &app.notice {
        Some(n) if n.bad => (shared::error_then(&n.text), p::ERROR),
        _ if seen.running => (words::foot_running().to_owned(), p::WARNING),
        Some(n) => (n.text.clone(), p::GOOD),
        None => (words::foot().to_owned(), p::DIM),
    };
    s.text(area, text, SMALL, Fit::Wrap, colour);
}
