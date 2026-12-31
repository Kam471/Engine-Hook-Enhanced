//! Mods with code of their own: a `.dll` or an `.asi` (the same thing under
//! another name) that the player put in the mods folder. Such code can do all
//! that the player's account can, and nothing here makes it safe. What is held
//! is one thing: no code runs that the player has not seen and confirmed.
//!
//! - Off as shipped. The player turns it on in the launcher, and then confirms
//!   each file ([`consent`]); a file that changed is another file.
//! - Only files right in the mods folder, held open from the check to the load
//!   ([`file`]): what was confirmed is what runs.
//! - Loaded once, when every hook of ours is in and before the title's first
//!   instruction ([`load`]). The launcher only reads the bytes.
//!
//! For players: `docs/modding.md`, "Mods with their own code".

pub(crate) mod consent;
pub(crate) mod file;
mod load;
pub(crate) mod signature;
#[cfg(test)]
pub(crate) mod tests;

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use consent::Consent;
use file::Held;
pub(crate) use load::{CRASHED, HUNG, OVER_HOOK, load};

/// The files of this start, open since they were checked.
static PLAN: Mutex<Vec<Held>> = Mutex::new(Vec::new());

/// The files right in `mods_dir` that carry code, by name, in the order they
/// are loaded in.
pub(crate) fn list(mods_dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(mods_dir) else { return Vec::new() };
    // A name that is not Unicode cannot be shown or confirmed as it is.
    let names = entries.flatten().filter(|e| !e.file_type().is_ok_and(|t| t.is_dir())).filter_map(|e| e.file_name().into_string().ok());
    let mut names: Vec<String> = names.filter(|name| file::is_code(name)).collect();
    names.sort_by_key(|name| (name.to_lowercase(), name.clone()));
    names
}

/// Whether the player said yes to exactly this file.
fn checked(mods_dir: &Path, name: &str, consent: &Consent) -> Result<Held, String> {
    if !consent.knows(name) {
        return Err("it was not allowed on the launcher's Mods page".to_owned());
    }
    let held = file::hold(mods_dir, name)?;
    if !consent.allows(name, &held.hash) {
        return Err(format!("it changed since it was allowed (its SHA-256 is now {}); allow it again on the launcher's Mods page", held.hash));
    }
    Ok(held)
}

/// Checks the files at the start of the game and keeps those to load open.
/// `off`: this start has no mods. Their names come back.
pub(crate) fn at_start(data_dir: &Path, off: bool) -> Vec<String> {
    let mods_dir = data_dir.join(enginehook_mods::DIR);
    let names = list(&mods_dir);
    if names.is_empty() {
        return names;
    }
    let consent = Consent::read(data_dir).unwrap_or_else(|why| {
        tracing::warn!("mods: the list of allowed mods with code does not count ({why}): none is loaded");
        Consent::default()
    });
    if off || !consent.on {
        let why = if off { "this start has no mods" } else { "mods with their own code are off" };
        tracing::info!("mods: {} with their own code not loaded: {why}", names.len());
        return Vec::new();
    }
    if file::is_elevated() {
        tracing::warn!("mods: mods with their own code are not loaded while EngineHook runs as administrator: they would have those rights too");
        return Vec::new();
    }
    let mut plan = Vec::new();
    for name in names {
        match checked(&mods_dir, &name, &consent) {
            Ok(held) => {
                tracing::warn!("mods: FOREIGN CODE \"{name}\" sha256={} bytes={}: allowed by the player, loaded before the game starts", held.hash, held.size);
                plan.push(held);
            }
            Err(why) => tracing::warn!("mods: \"{name}\" is not loaded: {why}"),
        }
    }
    let ids = plan.iter().map(|held| held.name.clone()).collect();
    *PLAN.lock().unwrap_or_else(PoisonError::into_inner) = plan;
    ids
}

/// Nothing is loaded in this start after all.
pub(crate) fn forget() {
    PLAN.lock().unwrap_or_else(PoisonError::into_inner).clear();
}
