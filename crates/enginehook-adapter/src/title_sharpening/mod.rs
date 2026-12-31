//! Seam `policy/title-sharpening`: the strength of the title's own sharpening.
//!
//! The title copies the strength of its settings into one global when they
//! change, and the renderer goes by the global. Nothing is redirected for this
//! seam: `policy/title-settings` already stands at the settings update and calls
//! [`update`] there. Left to the title, nothing is written.
//!
//! Cost: two relaxed loads per settings update.

mod install;
#[cfg(test)]
mod tests;

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use enginehook_contract::refusal::{Refusal, stop};
use enginehook_settings::hub;

pub use install::{audit, install, install_table};

/// Seam of the title's sharpening.
pub const SEAM: &str = "policy/title-sharpening";

/// The settings update ran before the seam was installed.
const NOT_INSTALLED: Refusal = Refusal::new("title-sharpening-not-installed");

/// What the installed rows say.
struct Installed {
    /// The strength the renderer goes by, in this process.
    global: usize,
    /// The title's own strength, from the settings manager.
    member: usize,
}

static INSTALLED: OnceLock<Installed> = OnceLock::new();
/// The global holds a choice of the player's.
static HELD: AtomicBool = AtomicBool::new(false);

/// Stores `choice` in `global`, or gives the title's `own` back after a choice;
/// answers whether anything was written. The title stores its own again when its
/// settings change, and the next update puts the choice back.
fn follow(global: &AtomicU32, held: &AtomicBool, choice: Option<f32>, own: impl FnOnce() -> u32) -> bool {
    let wanted = match choice {
        Some(strength) => strength.to_bits(),
        None if held.load(Ordering::Relaxed) => own(),
        None => return false,
    };
    held.store(choice.is_some(), Ordering::Relaxed);
    let other = global.load(Ordering::Relaxed) != wanted;
    if other {
        global.store(wanted, Ordering::Relaxed);
    }
    other
}

/// At the title's settings update of `manager`, once a frame.
pub fn update(manager: *const u8) {
    let choice = hub::sharpness();
    if choice.is_none() && !HELD.load(Ordering::Relaxed) {
        return;
    }
    let Some(installed) = INSTALLED.get() else { stop(SEAM, NOT_INSTALLED) };
    if manager.is_null() {
        return;
    }
    // SAFETY: the title's own aligned `f32` global (every row names it); the
    // title stores and reads it whole too.
    let global = unsafe { AtomicU32::from_ptr(installed.global as *mut u32) };
    // SAFETY: the live manager the title passed; the member is where the title
    // itself reads it (rows `current` and `take`), aligned.
    let own = || unsafe { manager.add(installed.member).cast::<u32>().read_volatile() };
    if follow(global, &HELD, choice, own) {
        tracing::info!(strength = f32::from_bits(global.load(Ordering::Relaxed)), chosen = choice.is_some(), "settings: the strength of the game's sharpening");
    }
}
