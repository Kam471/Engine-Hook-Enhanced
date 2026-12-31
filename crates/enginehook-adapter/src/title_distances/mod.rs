//! Seam `policy/title-distances`: how far the title shows its grass and the
//! detailed models of the ground and the surroundings, lowered to the title's
//! own numbers for the Xbox Series S.
//!
//! The title keeps 32 distance factors in one table, which its world start
//! fills (with other numbers on the small console) and one function reads once
//! a frame. Nothing is redirected for this seam: `policy/title-settings` already
//! stands at the world start and at the settings update, and calls
//! [`after_start`] and [`update`] there. Left to the title, nothing is written.
//!
//! Cost: two relaxed loads per settings update.

mod install;
#[cfg(test)]
mod tests;

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};

use enginehook_contract::refusal::{Refusal, stop};
use enginehook_settings::distances::{Distances, GrassDistance, WorldDistances};
use enginehook_settings::hub;

use install::{LEVELS, Level};
pub use install::{audit, install, install_table};

/// Seam of the distances.
pub const SEAM: &str = "policy/title-distances";

/// A hook ran before the table's address was stored.
const NOT_INSTALLED: Refusal = Refusal::new("title-distances-not-installed");

/// What the installed rows say.
struct Installed {
    /// The title's table, in this process.
    table: usize,
    levels: [Level; LEVELS],
}

static INSTALLED: OnceLock<Installed> = OnceLock::new();
/// The title's own numbers of the entries, read after its first world start,
/// before anything of ours was written.
static OWN: OnceLock<[f32; LEVELS]> = OnceLock::new();
/// The choice the table holds ([`Distances::code`]).
static HELD: AtomicU8 = AtomicU8::new(0);

/// What `level` holds under `choice`, from the title's `own` number: never more
/// than the title's own.
fn asked(level: &Level, own: f32, choice: Distances) -> f32 {
    let small = level.small.min(own);
    let grass = level.entry == install::GRASS;
    match (grass, choice.grass, choice.world) {
        (true, GrassDistance::SeriesS, _) | (false, _, WorldDistances::SeriesS) => small,
        (true, GrassDistance::Between, _) => (own + small) / 2.0,
        (true, GrassDistance::Title, _) | (false, _, WorldDistances::Title) => own,
    }
}

/// Stores `choice` in the table at `table`: the entries that hold another
/// number, each whole. How many were written.
///
/// # Safety
/// `table` is the title's table, 32 aligned `f32`.
unsafe fn store(table: usize, levels: &[Level; LEVELS], own: &[f32; LEVELS], choice: Distances) -> usize {
    let mut written = 0;
    for (level, own) in levels.iter().zip(own) {
        // SAFETY: an entry of the table (`install::plan` bounds it). The title
        // reads each one whole, so a frame has the old number or the new.
        let at = unsafe { AtomicU32::from_ptr((table + level.entry) as *mut u32) };
        let ours = asked(level, *own, choice).to_bits();
        if at.load(Ordering::Relaxed) != ours {
            at.store(ours, Ordering::Relaxed);
            written += 1;
        }
    }
    written
}

/// After the title's world start, which has just filled the table: the
/// player's choice goes back in.
pub fn after_start() {
    let Some(installed) = INSTALLED.get() else { stop(SEAM, NOT_INSTALLED) };
    let own = OWN.get_or_init(|| {
        installed.levels.map(|level| {
            // SAFETY: as in `store`.
            f32::from_bits(unsafe { AtomicU32::from_ptr((installed.table + level.entry) as *mut u32) }.load(Ordering::Relaxed))
        })
    });
    // The title filled the table itself: it holds its own numbers.
    HELD.store(0, Ordering::Relaxed);
    follow(installed, own, hub::distances());
}

/// At the title's settings update, once a frame: a choice changed in F10 goes
/// into the table, or the title's own numbers go back. Before the first world
/// start there is nothing to change.
pub fn update() {
    let code = hub::distances();
    if code.code() == HELD.load(Ordering::Relaxed) {
        return;
    }
    if let (Some(installed), Some(own)) = (INSTALLED.get(), OWN.get()) {
        follow(installed, own, code);
    }
}

fn follow(installed: &Installed, own: &[f32; LEVELS], choice: Distances) {
    if HELD.swap(choice.code(), Ordering::Relaxed) == choice.code() {
        return;
    }
    // SAFETY: the table of the installed image.
    let written = unsafe { store(installed.table, &installed.levels, own, choice) };
    tracing::info!(grass = choice.grass.key(), world = choice.world.key(), written, "distances: the player's choice stands");
}
