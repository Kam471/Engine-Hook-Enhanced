//! Seam `policy/exit-game`: the title's own Exit Game row, in Story too.
//!
//! The pause menu has the row, its question and its answers; it hides the row
//! while the mode is Story. The seam shows it there, at the one call that
//! says so. Only the answer "Yes" sends the row's event; when the row was
//! ours, that event ends the title through the listener, which is what the
//! window's close button does. Every other event, and the row's own in
//! another mode, goes on as it came.

mod install;
#[cfg(test)]
mod tests;

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use enginehook_contract::elog;
use enginehook_contract::refusal::{Refusal, stop};

pub use install::{audit, install};

/// Seam of the Exit Game row.
pub const SEAM: &str = "policy/exit-game";

const UNRESOLVED: Refusal = Refusal::new("exit-game-hook-without-install");
const NO_LISTENER: Refusal = Refusal::new("exit-game-without-shutdown");

/// The name of the event the row's "Yes" sends.
const EXIT_GAME: u32 = 0xF352_993A;
/// Where an interface event has its name.
const NAME_AT: usize = 0x20;
/// What the title's function returns when no script takes an event.
const NOBODY_TOOK_IT: usize = 0;

type Show = extern "system" fn(usize, u8) -> usize;
type Event = extern "system" fn(usize) -> usize;

/// The title's functions behind the hooks, set before the first call reaches one.
static SHOW: AtomicUsize = AtomicUsize::new(0);
static EVENT: AtomicUsize = AtomicUsize::new(0);
/// The row of the menu now open is there because of this seam: the mode is Story.
static OURS: AtomicBool = AtomicBool::new(false);

/// Told that the player confirmed the row. Called on a thread of the title's:
/// it must return at once.
pub type Listener = fn();

static LISTENER: OnceLock<Listener> = OnceLock::new();

/// Who ends the title. One, once.
pub fn tell(listener: Listener) -> bool {
    LISTENER.set(listener).is_ok()
}

/// In place of the call that says whether the row is shown, as the pause menu opens.
extern "system" fn row_shown(menu: usize, shown: u8) -> usize {
    let show = SHOW.load(Ordering::Acquire);
    if show == 0 {
        stop(SEAM, UNRESOLVED);
    }
    // SAFETY: `install` stored the function the call named, of this signature.
    let show = unsafe { std::mem::transmute::<usize, Show>(show) };
    // The title's answer is "the mode is not Story".
    let story = shown == 0;
    OURS.store(story, Ordering::Release);
    if story {
        static TOLD: AtomicBool = AtomicBool::new(false);
        if !TOLD.swap(true, Ordering::Relaxed) {
            elog!(title, info, "exit-game: the pause menu opens in Story, its Exit Game row is shown (said once)");
        }
    }
    show(menu, 1)
}

/// Whether the event is the "Yes" of the row this seam showed.
fn confirmed(name: u32, ours: bool) -> bool {
    name == EXIT_GAME && ours
}

/// In place of the interface's step that sends an event to the scripts.
extern "system" fn menu_event(state: usize) -> usize {
    // SAFETY: the interface's live state; the title's function reads the name there too.
    let name = unsafe { ((state + NAME_AT) as *const u32).read_unaligned() };
    if confirmed(name, OURS.load(Ordering::Acquire)) {
        let Some(listener) = LISTENER.get() else { stop(SEAM, NO_LISTENER) };
        elog!(title, info, "exit-game: event {name:#010x} (EXIT_GAME) in Story: the player chose Exit Game and confirmed");
        listener();
        return NOBODY_TOOK_IT;
    }
    if name == EXIT_GAME {
        elog!(title, info, "exit-game: event {name:#010x} (EXIT_GAME) outside Story, left to the title");
    }
    let event = EVENT.load(Ordering::Acquire);
    if event == 0 {
        stop(SEAM, UNRESOLVED);
    }
    // SAFETY: `install` stored the way into the function as it was, of this signature.
    let event = unsafe { std::mem::transmute::<usize, Event>(event) };
    event(state)
}
