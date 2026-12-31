//! Data folders of earlier versions: what they kept in `data/cache/` (or in
//! the folder `cache_dir` named) and beside `saves` goes to the places of
//! [`layout`]. Every command and the launcher come through here before they
//! open anything.
//!
//! - Only renames on one disk: nothing is converted again or copied, so it
//!   takes no time and no room. A folder on another disk is a refusal.
//! - Each rename stands alone. A start that ends in between leaves the rest in
//!   its old place, and the next one goes on from there.
//! - A store in both places is a refusal: none of the two is chosen, and
//!   nothing is moved. Of what a start makes again by itself the new one stays.
//! - A program that runs on the old places holds their locks: nothing is moved.
//! - A file with the name of the old folder ([`layout::OLD_CONVERTED`]) stays in
//!   its place. An earlier version cannot make that folder then, and stops
//!   before it converts everything a second time.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use enginehook_cache::{CACHE_IN_USE, KindLock, rename_order, renames};
use enginehook_contract::refusal::Refusal;
use enginehook_host::config::Chosen;
use enginehook_host::{Config, data_folder, layout};

/// Another process has the old folders open.
const IN_USE: &str = "game-data-move-in-use";
/// The same store in the old place and in the new one.
const TWICE: &str = "game-data-in-two-places";
/// The old folder is a link, so its files are on another disk.
const LINKED: &str = "game-data-old-folder-is-a-link";
/// What the named folder held is in the data folder now, or the other way round.
const ELSEWHERE: &str = "game-data-elsewhere";

/// The lock of the move itself. It is deleted last: while it is there, a move
/// has not ended.
const MOVING: &str = "moving";
const MOVING_LOCK: &str = "moving.lock";
/// How long another process may take: its renames, or its end.
const PATIENCE: Duration = Duration::from_secs(10);
/// What no version names, kept when the old folder goes.
const LEFT: &str = "enginehook-left";

/// The first line of the file in the old folder's place...
const HERE: &str = "EngineHook's game data is in the folders `assets` and `compiled` beside this file.";
/// ...or when it went to the data folder.
const AWAY: &str = "EngineHook's game data is in the data folder now: its folders `assets` and `compiled`.";
const WHY: &str = "This file keeps earlier versions of EngineHook from converting the whole game again. \
                   Delete it when you do not use one any more.";

/// The kinds under the old folder: name, folder and name now.
const KINDS: [(&str, &str, &str); 6] = [
    (layout::OLD_TEXTURES, layout::ASSETS, layout::TEXTURES),
    (layout::OLD_WORLD, layout::ASSETS, layout::WORLD),
    // Of the pictures that ViceHook's mods put in (`crate::vise`).
    (MOD_TEXTURES, layout::ASSETS, MOD_TEXTURES),
    // Whole sets of shaders of a version before the store, for the launcher to delete.
    (layout::SHADERS, SHADERS, layout::SHADERS),
    (layout::PIPELINES, layout::COMPILED, layout::PIPELINES),
    (layout::OLD_PIPELINE_LISTS, layout::COMPILED, layout::PIPELINE_LISTS),
];
const MOD_TEXTURES: &str = enginehook_adapter::dstorage::texture_store::mods::STORE_KIND;
const SHADERS: &str = "assets/shaders";
/// The store of shaders and pipeline logs, first: it alone has no lock here.
const STORE: &str = "p2";
/// Small files, which a start makes again.
const FILES: [(&str, &str); 4] =
    [("shaders.device", SHADERS), ("interface-programs", SHADERS), ("screen-effect-programs", SHADERS), ("pipelines.epoch", layout::COMPILED)];
const SETTINGS: [&str; 4] =
    [enginehook_settings::file::FILE_NAME, layout::LAUNCHER_SETTINGS, layout::KEYS, "enginehook-keys.old.ini"];

/// What was done, until there is a log ([`say`]).
static NOTES: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn note(text: String) {
    NOTES.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(text);
}

/// Writes down what was moved. After the log is open.
pub(crate) fn say() {
    for text in std::mem::take(&mut *NOTES.lock().unwrap_or_else(std::sync::PoisonError::into_inner)) {
        tracing::info!("data folder of an earlier version: {text}");
    }
}

/// The settings file, for who reads it before anything is moved: at the first
/// start of this version it is still beside `saves`.
pub(crate) fn settings_file(config: &Config) -> PathBuf {
    let name = enginehook_settings::file::FILE_NAME;
    let (now, before) = (config.settings_dir().join(name), config.data_dir.join(name));
    if !now.is_file() && before.is_file() { before } else { now }
}

/// [`data_folder::open_for`], with everything in its present place.
pub(crate) fn open_for(title: Option<&Path>) -> Result<Config> {
    let config = data_folder::open_for(title)?;
    Ok(if bring(&config)? { Config::load()? } else { config })
}

/// The configuration for the launcher, which shows a folder in a wrong place
/// itself: nothing is moved there.
pub(crate) fn load() -> Result<Config> {
    let config = Config::load()?;
    if data_folder::check_place(&config).is_err() {
        return Ok(config);
    }
    Ok(if bring(&config)? { Config::load()? } else { config })
}

/// Moves what is still in an old place. `true`: the settings file has the new
/// key for the game data folder.
fn bring(config: &Config) -> Result<bool> {
    let new = &config.game_data_dir;
    // In the default place; or a data folder was named that still has it there.
    let inside = new.join(layout::OLD_CACHE);
    let still_inside = [layout::OLD_CONVERTED, MOVING_LOCK].iter().any(|name| inside.join(name).exists()) && !new.join(layout::OLD_CONVERTED).is_dir();
    let old = if config.game_data_from == Chosen::Default || still_inside { inside } else { new.clone() };
    game_data(&old, new)?;
    settings(&config.data_dir)?;
    achievements(&config.data_dir)?;
    // The old key is still read: a file that cannot be written is no stop.
    Ok(config.name_game_data().unwrap_or_else(|e| {
        note(format!("the settings file keeps the earlier name of the game data folder: {e:#}"));
        false
    }))
}

fn is_link(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink())
}

fn game_data(old: &Path, new: &Path) -> Result<()> {
    let folder = old.join(layout::OLD_CONVERTED);
    let apart = old != new;
    let lock = old.join(MOVING_LOCK);
    let loose = [Some(layout::OLD_IMAGES), apart.then_some(layout::TEMP)].into_iter().flatten().any(|name| old.join(name).is_dir());
    if !folder.is_dir() {
        elsewhere(old, new, &folder)?;
        if !loose && !lock.exists() && !old.join(layout::DRIVER_NAMES).exists() {
            return Ok(());
        }
    }
    for path in [old, &folder] {
        ensure!(
            !is_link(path) || !apart,
            "{LINKED}: {} is a link to another folder, and EngineHook moves its data by name, on one disk only. \
             Remove the link, and name the folder it leads to with `game_data_dir` under [paths] in {}",
            path.display(),
            layout::CONFIG
        );
    }
    let _moving = held(old, MOVING)?;
    {
        // A program of before has these while it runs.
        let _locks = if folder.is_dir() { KINDS.iter().map(|(kind, ..)| held(&folder, kind)).collect::<Result<Vec<_>>>()? } else { Vec::new() };
        let stores = stores(&folder, new)?;
        if let Some((from, to)) = stores.iter().find(|(_, to)| to.exists()) {
            bail!(
                "{TWICE}: {} and {} are the same data of two versions. Nothing was moved. Delete the one you do not need, then start again",
                from.display(),
                to.display()
            );
        }
        for (from, to) in &stores {
            rename(from, to)?;
        }
        if folder.is_dir() {
            for (kind, at, name) in KINDS {
                rename_order((&folder, kind), (&new.join(at), name)).map_err(|r| named(r, &folder))?;
            }
        }
        let made_again = FILES.iter().map(|(name, at)| (folder.join(name), new.join(at).join(name)));
        let images = (old.join(layout::OLD_IMAGES), new.join(layout::ASSETS).join(layout::PROGRAM));
        let names = (old.join(layout::DRIVER_NAMES), layout::compiled(new).join(layout::DRIVER_NAMES));
        let temp = apart.then(|| (old.join(layout::TEMP), new.join(layout::TEMP)));
        for (from, to) in made_again.chain([images, names]).chain(temp) {
            if !from.exists() {
                continue;
            }
            if to.exists() {
                note(format!("{} was left: there is a newer one", from.display()));
                continue;
            }
            rename(&from, &to)?;
        }
    }
    close(&folder, if apart { AWAY } else { HERE })?;
    drop(_moving);
    // Another process may have it by now: it deletes it then.
    let _ = std::fs::remove_file(lock);
    Ok(())
}

/// A folder without old data: is what it had in the other of the two places
/// that the old name could mean?
fn elsewhere(old: &Path, new: &Path, folder: &Path) -> Result<()> {
    if new.join(layout::ASSETS).exists() {
        return Ok(());
    }
    let (there, here) = if old != new {
        (old.join(layout::ASSETS).is_dir(), old)
    } else {
        (std::fs::read_to_string(folder).is_ok_and(|text| text.starts_with(AWAY)), new)
    };
    ensure!(
        !there,
        "{ELSEWHERE}: the converted game is {}, not in {}. Name its folder with `game_data_dir` under [paths] in {}, or ENGINEHOOK_GAME_DATA_DIR; \
         without them it is the data folder",
        if old == new { "in the data folder that this folder was in".to_owned() } else { format!("in {}", here.display()) },
        new.display(),
        layout::CONFIG
    );
    Ok(())
}

/// What must not be made a second time, each with its new path.
fn stores(folder: &Path, new: &Path) -> Result<Vec<(PathBuf, PathBuf)>> {
    if !folder.is_dir() {
        return Ok(Vec::new());
    }
    let store = folder.join(STORE);
    let mut all: Vec<_> = store.is_dir().then(|| (store, new.join(SHADERS).join(STORE))).into_iter().collect();
    for (kind, at, name) in KINDS {
        all.extend(renames((folder, kind), (&new.join(at), name)).map_err(|r| named(r, folder))?);
    }
    Ok(all)
}

fn named(refusal: Refusal, folder: &Path) -> anyhow::Error {
    anyhow::anyhow!("{}: {} could not be read or written", refusal.name(), folder.display())
}

/// The lock `name` in `folder`, waited for: another start may be moving, a game
/// ending.
fn held<'a>(folder: &'a Path, name: &'a str) -> Result<KindLock<'a>> {
    let begun = Instant::now();
    loop {
        match KindLock::take(folder, name) {
            Ok(lock) => return Ok(lock),
            Err(r) if r == CACHE_IN_USE && begun.elapsed() < PATIENCE => std::thread::sleep(Duration::from_millis(100)),
            Err(r) if r == CACHE_IN_USE => {
                bail!("{IN_USE}: a game or a preparation still uses {}. Close it, then start again: this version gives its folders new names", folder.display())
            }
            Err(r) => return Err(named(r, folder)),
        }
    }
}

fn rename(from: &Path, to: &Path) -> Result<()> {
    let parent = to.parent().context("a folder above the new place")?;
    std::fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    std::fs::rename(from, to).with_context(|| {
        format!("game-data-not-moved: {} could not become {}. Nothing is lost: close what uses it, then start again", from.display(), to.display())
    })?;
    note(format!("{} is {} now", from.display(), to.display()));
    Ok(())
}

/// Puts the file in the place of the emptied old folder.
fn close(folder: &Path, first: &str) -> Result<()> {
    if folder.is_dir() {
        for (kind, ..) in KINDS {
            let _ = std::fs::remove_file(folder.join(format!("{kind}.lock")));
        }
        if std::fs::remove_dir(folder).is_err() {
            let left = folder.with_file_name(LEFT);
            if left.exists() {
                note(format!("{} stays: it holds files no version names", folder.display()));
                return Ok(());
            }
            rename(folder, &left)?;
        }
    }
    if folder.exists() {
        return Ok(());
    }
    enginehook_contract::durable::save(folder, format!("{first}\n{WHY}\n")).with_context(|| format!("writing {}", folder.display()))
}

/// The settings files, from the data folder into its `settings`.
fn settings(data: &Path) -> Result<()> {
    into(data, layout::SETTINGS, SETTINGS.map(Into::into))
}

/// The achievements, and what was set aside of a damaged file, from the data
/// folder into its `saves`.
fn achievements(data: &Path) -> Result<()> {
    let stem = layout::ACHIEVEMENTS.strip_suffix("txt").unwrap_or(layout::ACHIEVEMENTS);
    let loose = std::fs::read_dir(data).into_iter().flatten().flatten().map(|e| e.file_name());
    into(data, layout::SAVES, loose.filter(|name| name.to_str().is_some_and(|name| name.starts_with(stem) && name.ends_with(".txt"))))
}

/// Files that lie loose in `data`, into its folder `sub`.
fn into(data: &Path, sub: &str, names: impl IntoIterator<Item = std::ffi::OsString>) -> Result<()> {
    let folder = data.join(sub);
    for name in names {
        let (from, to) = (data.join(&name), folder.join(&name));
        if !from.is_file() {
            continue;
        }
        if to.exists() {
            note(format!("{} was left: {} is in use", from.display(), to.display()));
            continue;
        }
        match rename(&from, &to) {
            // Another start was faster.
            Err(e) if to.exists() && e.downcast_ref::<std::io::Error>().is_some_and(|e| e.kind() == ErrorKind::NotFound) => {}
            done => done?,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
