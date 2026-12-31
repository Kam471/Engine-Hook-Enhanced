//! The first start, led: the game folder, what this PC has, how the game's files
//! are kept, the preparation.
//! It uses the window's own frame: the rail shows the numbered steps, the page
//! the step in hand. A player whose settings file exists never sees it, and
//! one who does not want it leaves it with one press.

use enginehook_host::config::file::Folder;

use super::app::App;
use super::canvas::{Fit, Font, Rect};
use super::page_play::{self, alert, folder_field, folder_state};
use super::pages::{self, Frame, RAIL};
use super::palette as p;
use super::scene::{BODY, Button, HEAD, Id, STRONG, Scene};
use super::words;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Folder,
    Pc,
    Files,
    Prepare,
}

impl Step {
    pub const ALL: [Step; 4] = [Step::Folder, Step::Pc, Step::Files, Step::Prepare];

    fn at(self) -> usize {
        Step::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }

    pub fn name(self) -> &'static str {
        match self {
            Step::Folder => words::guide_step_folder(),
            Step::Pc => words::guide_step_pc(),
            Step::Files => words::guide_step_files(),
            Step::Prepare => words::guide_step_prepare(),
        }
    }

    pub fn before(self) -> Option<Step> {
        self.at().checked_sub(1).map(|at| Step::ALL[at])
    }

    pub fn after(self) -> Option<Step> {
        Step::ALL.get(self.at() + 1).copied()
    }
}

/// Whether this player is led: nobody has settings yet (the game writes them
/// at its first start), and nothing stands in the way that the Play page
/// has to say first.
pub(super) fn wanted(app: &App) -> bool {
    app.first && app.config.is_ok() && app.misplaced.is_none()
}

/// Everything the guide leads to is there already.
pub(super) fn over(app: &App) -> bool {
    app.game.starts() && app.room.is_some_and(|room| room.converted)
}

/// Whether the step's large button can be pressed.
pub(super) fn goes_on(step: Step, app: &App) -> bool {
    match step {
        Step::Folder => app.game.starts(),
        Step::Pc => true,
        // Nothing is chosen for the player.
        Step::Files => app.room.is_some() && app.kept().is_some(),
        Step::Prepare => app.blocked().is_none(),
    }
}

/// The steps in the rail, in place of the pages.
pub(super) fn rail(step: Step, app: &App, s: &mut Scene, frame: Frame) {
    let _ = frame;
    s.text(Rect::new(28, 88, RAIL - 40, 18), words::guide_title(), Font { size: 11, bold: true }, Fit::Left, p::OFF);
    for (i, one) in Step::ALL.into_iter().enumerate() {
        let y = 122 + i as i32 * 60;
        let done = i < step.at() || (one == Step::Folder && app.game.starts() && step != one);
        let now = one == step;
        let colour = if done { p::GOOD } else if now { p::ACCENT } else { p::LINE };
        if now {
            s.fill(Rect::new(12, y - 8, RAIL - 24, 48), 8, p::RAISED);
        }
        let ring = Rect::new(24, y, 32, 32);
        s.frame(ring, 16, 2, colour);
        let sign = if done { "\u{2713}".to_owned() } else { (i + 1).to_string() };
        s.text(ring, sign, STRONG, Fit::Centre, if colour == p::LINE { p::OFF } else { colour });
        s.text(Rect::new(68, y, RAIL - 84, 32), one.name(), if now { STRONG } else { BODY }, Fit::Left, if done || now { p::TEXT } else { p::OFF });
        if i + 1 < Step::ALL.len() {
            s.fill(Rect::new(39, y + 36, 2, 20), 1, p::LINE);
        }
    }
}

/// What a fact of the PC means for the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    Good,
    /// It may not be enough: the advice says what to do.
    Warning,
    Bad,
    /// Still looked at, or only the game's start can tell.
    Open,
    /// Said without a verdict: there is no rule for it.
    Plain,
}

pub(super) struct Fact {
    pub name: &'static str,
    pub found: String,
    pub verdict: Verdict,
    /// What to do about it, in plain words.
    pub advice: Option<String>,
    /// A button that helps.
    pub button: Option<(Id, &'static str)>,
}

const GB: u64 = 1 << 30;
/// Memory and page file together that the game wants: it was measured at 21 to 27 GiB
/// itself, its graphics memory included, and at the limit it ends without a word.
const COMMIT: u64 = 36 << 30;

/// What the PC has, against what the game needs.
pub(super) fn facts(app: &App) -> Vec<Fact> {
    let fact = |name, found: String, verdict| Fact { name, found, verdict, advice: None, button: None };
    let mut out = Vec::new();
    // A name some layer made up can be of any length.
    let short = |card: &String| if card.chars().count() > 44 { format!("{}\u{2026}", card.chars().take(43).collect::<String>().trim_end()) } else { card.clone() };
    out.push(match app.pc.as_ref().map(|pc| pc.card.as_ref().map(short)) {
        None => fact(words::pc_card(), words::pc_looking().to_owned(), Verdict::Open),
        Some(None) => fact(words::pc_card(), words::pc_card_unknown().to_owned(), Verdict::Open),
        Some(Some(card)) => match app.pc.as_ref().and_then(|pc| pc.refused) {
            Some(stop) => Fact { advice: Some(words::pc_card_refused(stop)), ..fact(words::pc_card(), card, Verdict::Bad) },
            None => fact(words::pc_card(), card, Verdict::Good),
        },
    });
    out.push(fact(words::pc_card_features(), words::pc_at_the_start().to_owned(), Verdict::Open));
    if let Some(pc) = &app.pc {
        out.push(if pc.avx2 {
            fact(words::pc_processor(), words::pc_processor_good().to_owned(), Verdict::Good)
        } else {
            Fact { advice: Some(words::pc_processor_old().to_owned()), ..fact(words::pc_processor(), words::pc_processor_bad().to_owned(), Verdict::Bad) }
        });
        if let Some(memory) = pc.memory {
            let found = words::gigabytes(memory.div_ceil(GB));
            out.push(match pc.commit.filter(|&commit| commit < COMMIT) {
                Some(commit) => Fact { advice: Some(words::pc_memory_short(commit / GB, COMMIT / GB)), ..fact(words::pc_memory(), found, Verdict::Warning) },
                None => fact(words::pc_memory(), found, Verdict::Plain),
            });
        }
    }
    out.push(match app.room {
        None => fact(words::pc_space(), words::pc_looking().to_owned(), Verdict::Open),
        Some(room) if room.converted => fact(words::pc_space(), words::pc_space_done(room.streams).to_owned(), Verdict::Good),
        Some(room) => {
            let found = match room.free {
                Some(free) => words::pc_space_found(free / GB, room.needed().div_ceil(GB)),
                None => words::pc_space_unknown(room.needed().div_ceil(GB)),
            };
            if room.is_short() {
                let missing = room.needed().saturating_sub(room.free.unwrap_or(0)).div_ceil(GB);
                let usable = app.folder_locked(Folder::GameData).is_none();
                Fact {
                    advice: Some(words::pc_space_short(missing)),
                    button: usable.then_some((Id::Pick(Folder::GameData), words::pc_space_button())),
                    ..fact(words::pc_space(), found, Verdict::Warning)
                }
            } else {
                fact(words::pc_space(), found, if room.free.is_some() { Verdict::Good } else { Verdict::Open })
            }
        }
    });
    out
}

fn head(step: Step, s: &mut Scene, area: Rect, intro: &str) -> i32 {
    s.text(Rect::new(area.x, area.y, area.w, 20), words::guide_step_of(step.at() + 1, Step::ALL.len()), STRONG, Fit::Left, p::ACCENT);
    s.text(Rect::new(area.x, area.y + 22, area.w, 36), step.name(), HEAD, Fit::Left, p::TEXT);
    s.text(Rect::new(area.x, area.y + 64, area.w, 38), intro, BODY, Fit::Wrap, p::DIM);
    area.y + 112
}

/// Back, the way out of the guide, and the step's large button.
fn foot(step: Step, app: &App, s: &mut Scene, area: Rect, label: &str) {
    let y = area.bottom() - 52;
    let mut x = area.x;
    if step.before().is_some() {
        s.button(Id::Back, Rect::new(x, y + 8, 110, 36), words::button_back(), Button::Plain, true, true);
        x += 122;
    }
    s.button(Id::SkipGuide, Rect::new(x, y + 8, 150, 36), words::guide_skip(), Button::Plain, true, true);
    s.button(Id::Next, Rect::new(area.right() - 260, y, 260, 52), label, Button::Main, goes_on(step, app), true);
}

/// One way to keep the game's files, as a card that is pressed.
fn way(s: &mut Scene, id: Id, card: Rect, (name, text): (&str, &str), chosen: bool, enabled: bool) {
    s.fill(card, 8, if enabled && s.is_hover(id) { p::RAISED_HOVER } else { p::RAISED });
    s.frame(card, 8, if chosen { 2 } else { 1 }, if chosen { p::ACCENT } else { p::LINE });
    let mark = Rect::new(card.x + 18, card.y + 17, 18, 18);
    s.frame(mark, 9, 2, if chosen { p::ACCENT } else { p::OFF });
    if chosen {
        s.fill(mark.inset(5), 4, p::ACCENT);
    }
    let (x, w) = (card.x + 52, card.w - 68);
    s.text(Rect::new(x, card.y + 14, w, 24), name, STRONG, Fit::Left, if enabled { p::TEXT } else { p::OFF });
    s.text(Rect::new(x, card.y + 40, w, 40), text, BODY, Fit::Wrap, if enabled { p::DIM } else { p::OFF });
    s.target(id, card, enabled, true);
    s.ring(id, card, 8);
}

/// The step in hand. `why`: the page of the preparation says why it takes long.
pub(super) fn build(step: Step, app: &App, why: bool, s: &mut Scene, area: Rect) {
    if let Some(session) = &app.preparing {
        let top = head(Step::Prepare, s, area, words::guide_prepare_running());
        let rest = Rect::new(area.x, top, area.w, area.bottom() - top);
        return pages::prepare(app, session, why, s, rest);
    }
    match step {
        Step::Folder => {
            let top = head(step, s, area, words::guide_folder_intro());
            let card = Rect::new(area.x, top, area.w, 168);
            s.card(card);
            let (x, w) = (card.x + 16, card.w - 32);
            folder_field(app, s, Rect::new(x, card.y + 16, w, 34));
            folder_state(app, s, Rect::new(x, card.y + 60, w, 24));
            let locked = app.folder_locked(Folder::Game);
            let text = locked.map_or_else(|| app.game.detail(), |why| words::locked_then(&why, &app.game.detail()));
            s.text(Rect::new(x, card.y + 90, w, 38), text, BODY, Fit::Wrap, p::DIM);
            s.text(Rect::new(x, card.y + 136, w, 20), words::guide_folder_drop(), super::scene::SMALL, Fit::Left, p::OFF);
            foot(step, app, s, area, words::button_next());
        }
        Step::Pc => {
            let top = head(step, s, area, words::guide_pc_intro());
            let facts = facts(app);
            let card = Rect::new(area.x, top, area.w, facts.len() as i32 * 42 + 12);
            s.card(card);
            for (i, fact) in facts.iter().enumerate() {
                let row = Rect::new(card.x + 16, card.y + 6 + i as i32 * 42, card.w - 32, 42);
                if i > 0 {
                    s.fill(Rect::new(row.x, row.y, row.w, 1), 0, p::RAISED);
                }
                let colour = match fact.verdict {
                    Verdict::Good => p::GOOD,
                    Verdict::Warning => p::WARNING,
                    Verdict::Bad => p::ERROR,
                    Verdict::Open | Verdict::Plain => p::DIM,
                };
                let name = Rect::new(row.x, row.y + 9, 300, 24);
                if fact.verdict == Verdict::Plain {
                    s.text(Rect::new(name.x + 26, name.y, name.w - 26, name.h), fact.name, STRONG, Fit::Left, p::TEXT);
                } else {
                    s.state(name, fact.name, colour);
                }
                let ink = if matches!(fact.verdict, Verdict::Open | Verdict::Plain) { p::DIM } else { colour };
                s.text(Rect::new(row.x + 312, row.y + 9, row.w - 312, 24), fact.found.as_str(), BODY, Fit::Right, ink);
            }
            // The first thing that needs doing, in words. The page file last: the
            // game starts without it.
            let asks = |f: &&Fact| f.advice.is_some();
            if let Some(fact) = facts.iter().filter(asks).find(|f| f.name != words::pc_memory()).or_else(|| facts.iter().find(asks)) {
                let note = Rect::new(area.x, card.bottom() + 12, area.w, 74);
                let colour = if fact.verdict == Verdict::Bad { p::ERROR } else { p::WARNING };
                s.card(note);
                s.frame(note, 8, 1, colour);
                let wide = if fact.button.is_some() { 230 } else { 0 };
                s.text(Rect::new(note.x + 16, note.y + 10, note.w - 32 - wide, 54), fact.advice.clone().unwrap_or_default(), BODY, Fit::Wrap, p::TEXT);
                if let Some((id, label)) = fact.button {
                    s.button(id, Rect::new(note.right() - 226, note.y + 20, 210, 34), label, Button::Plain, true, true);
                }
            }
            foot(step, app, s, area, words::button_next());
        }
        Step::Files => {
            let top = head(step, s, area, words::guide_files_intro());
            let (kept, open) = (app.kept(), app.room.is_some() && !app.way_locked());
            let missing = app.room.map_or(0, |room| room.short_of_all());
            let card = Rect::new(area.x, top, area.w, 92);
            way(s, Id::FullCopy, card, (words::guide_files_full(), words::guide_files_full_text()), kept == Some(true), open && missing == 0);
            let card = Rect::new(area.x, card.bottom() + 12, area.w, 92);
            way(s, Id::SaveSpace, card, (words::guide_files_save(), words::guide_files_save_text()), kept == Some(false), open);
            let line = Rect::new(area.x, card.bottom() + 14, area.w, 34);
            if missing > 0 {
                let usable = app.folder_locked(Folder::GameData).is_none();
                s.state(Rect::new(line.x, line.y + 5, line.w - 230, 24), &words::guide_files_short(missing.div_ceil(GB)), p::WARNING);
                if usable {
                    s.button(Id::Pick(Folder::GameData), Rect::new(line.right() - 210, line.y, 210, 34), words::pc_space_button(), Button::Plain, true, true);
                }
            } else if let Some(free) = app.room.and_then(|room| room.free) {
                s.state(line, &words::guide_files_free(free / GB), p::GOOD);
            }
            foot(step, app, s, area, words::button_next());
        }
        Step::Prepare => {
            let top = head(step, s, area, words::guide_prepare_intro());
            let mut y = top;
            if let Some(message) = page_play::message(app) {
                alert(s, Rect::new(area.x, y, area.w, 118), &message);
                y += 130;
            }
            let lines = [words::guide_prepare_files(app.room.is_some_and(|room| room.streams)), words::guide_prepare_shaders(), words::guide_prepare_once(), words::guide_prepare_stop()];
            let card = Rect::new(area.x, y, area.w, lines.len() as i32 * 34 + 20);
            s.card(card);
            for (i, line) in lines.into_iter().enumerate() {
                let row = Rect::new(card.x + 16, card.y + 10 + i as i32 * 34, card.w - 32, 34);
                s.fill(Rect::new(row.x + 6, row.y + 14, 6, 6), 3, p::ACCENT);
                s.text(Rect::new(row.x + 26, row.y, row.w - 26, 34), line, BODY, Fit::Left, p::TEXT);
            }
            if let Some(why) = app.blocked() {
                s.state(Rect::new(area.x, card.bottom() + 12, area.w, 24), &why, p::WARNING);
            }
            foot(step, app, s, area, words::guide_prepare_button());
        }
    }
}

#[cfg(test)]
mod tests;
