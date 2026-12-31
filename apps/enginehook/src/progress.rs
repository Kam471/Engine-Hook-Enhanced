//! How far the preparation before play is ([`crate::prepare`]: the archive
//! pieces, the textures, the shaders, then the pipelines), and whether the
//! player stopped it or skipped the rest of a stage.
//!
//! The working threads only store atomics here. One view shows them
//! (`crate::launcher::page_prepare`), in one of two places: the launcher's
//! window, when the launcher started this process ([`link`]), or else a small
//! window of this process ([`crate::launcher::progress_window`]), opened before
//! the device. Closing either sets the cancel flag the
//! conversion checks per grab; the skip flag counts only in a stage that
//! allows it. No time-remaining estimate, only the elapsed time and what holds
//! the speed back ([`load`]). How many processors the work may use can be
//! chosen on the page while it runs ([`ask_processors`]).

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use enginehook_contract::boot_step;
use enginehook_host::conversion_threads::{self, Kept};

pub(crate) mod link;
pub(crate) mod load;
pub(crate) mod wire;

/// One stage of the conversion and the names of its progress lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Stage {
    /// The stage's name between the launcher and its child.
    pub(crate) id: &'static str,
    /// The stage (`Archive pieces`, `Textures`).
    pub(crate) name: &'static str,
    /// One group of work (`Archive`, `Source`) and its plural.
    pub(crate) group: &'static str,
    pub(crate) groups: &'static str,
    /// The unit counted in a group (`Pieces`, `Pages`).
    pub(crate) unit: &'static str,
    /// The player may skip the rest.
    pub(crate) skip: bool,
}

pub(crate) const PIECES: Stage = Stage { id: "pieces", name: "Archive pieces", group: "Archive", groups: "Archives", unit: "Pieces", skip: false };
pub(crate) const TEXTURES: Stage = Stage { id: "textures", name: "Textures", group: "Source", groups: "Sources", unit: "Items", skip: false };
pub(crate) const SHADERS: Stage = Stage { id: "shaders", name: "Shaders", group: "Pass", groups: "Passes", unit: "Shaders", skip: false };
pub(crate) const PIPELINES: Stage = Stage { id: "pipelines", name: "Pipelines", group: "List", groups: "Lists", unit: "Pipelines", skip: true };
/// A store's compaction after its stage (shown under that stage's step).
pub(crate) const COMPACT: Stage = Stage { id: "compact", name: "Reclaiming disk space", group: "Store", groups: "Stores", unit: "MiB moved", skip: false };
/// What there is to convert is looked for, nothing is written (shown under the
/// step of the archive pieces). Only the check after an interrupted conversion
/// counts something, in MiB.
pub(crate) const CHECK: Stage = Stage { id: "check", name: "Checking the archive pieces", group: "Archive", groups: "Archives", unit: "MiB read", skip: false };
/// The steps, in order.
pub(crate) const STEPS: [Stage; 4] = [PIECES, TEXTURES, SHADERS, PIPELINES];
/// The converted files packed again ([`crate::repack`]) and the check of them when the
/// last run did not end. No step of the preparation.
pub(crate) const REPACK: Stage = Stage { id: "repack", name: "Packing the game files again", group: "Store", groups: "Stores", unit: "MiB", skip: false };
pub(crate) const RECHECK: Stage = Stage { id: "recheck", name: "Checking the game files", group: "Store", groups: "Stores", unit: "MiB read", skip: false };
/// The step of what stands alone, beside the preparation: its page shows no steps, and its
/// time counts from the start of each stage, so that the time left can be told.
pub(crate) const ALONE: usize = STEPS.len();

/// What the player is told beside the work: why it is done again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Note {
    /// The converted archive pieces, or the textures, could not be used.
    Pieces,
    Textures,
}

impl Note {
    pub(crate) const ALL: [Note; 2] = [Note::Pieces, Note::Textures];

    /// Its name between the launcher and its child.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Note::Pieces => PIECES.id,
            Note::Textures => TEXTURES.id,
        }
    }
}

/// The preparation at one moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Snapshot {
    pub(crate) stage: Stage,
    /// The step of [`STEPS`] it belongs to, or [`ALONE`].
    pub(crate) step: usize,
    /// The group in work, its place and the number of groups.
    pub(crate) name: String,
    pub(crate) index: usize,
    pub(crate) count: usize,
    /// The units of this group; no total yet: 0.
    pub(crate) done: u64,
    pub(crate) total: u64,
    /// Since the view was opened; [`ALONE`]: since the stage began.
    pub(crate) seconds: u64,
    pub(crate) note: Option<Note>,
}

static STAGE: Mutex<Option<(Stage, usize)>> = Mutex::new(None);
static NOTE: Mutex<Option<Note>> = Mutex::new(None);
static NAME: Mutex<String> = Mutex::new(String::new());
static DONE: AtomicU64 = AtomicU64::new(0);
static TOTAL: AtomicU64 = AtomicU64::new(0);
static INDEX: AtomicUsize = AtomicUsize::new(0);
static COUNT: AtomicUsize = AtomicUsize::new(0);
static CANCEL: AtomicBool = AtomicBool::new(false);
static SKIP: AtomicBool = AtomicBool::new(false);
static BEGUN: Mutex<Option<Instant>> = Mutex::new(None);

fn stage_now() -> Option<(Stage, usize)> {
    *STAGE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What to show; `None` before the first stage with work.
pub(crate) fn snapshot() -> Option<Snapshot> {
    let (stage, step) = stage_now()?;
    let begun = *BEGUN.lock().unwrap_or_else(PoisonError::into_inner);
    Some(Snapshot {
        stage,
        step,
        name: NAME.lock().unwrap_or_else(PoisonError::into_inner).clone(),
        index: INDEX.load(Relaxed),
        count: COUNT.load(Relaxed),
        done: DONE.load(Relaxed),
        total: TOTAL.load(Relaxed),
        seconds: begun.map_or(0, |t| t.elapsed().as_secs()),
        note: *NOTE.lock().unwrap_or_else(PoisonError::into_inner),
    })
}

/// The player stopped the preparation, or nobody is left to watch it: the
/// item in hand is finished and the process ends.
pub(crate) fn ask_stop() {
    CANCEL.store(true, Relaxed);
}

/// The player skips the rest of the stage; nothing in one that must end.
pub(crate) fn ask_skip() {
    if stage_now().is_some_and(|(stage, _)| stage.skip) {
        SKIP.store(true, Relaxed);
    }
}

/// The player gives the work `processors` (`None`: automatic), at once and for
/// what is still to come. The settings of this process hear of it, so that they
/// never write the older number back.
pub(crate) fn ask_processors(processors: Option<u16>) {
    conversion_threads::choose(processors.map(usize::from));
    enginehook_settings::hub::conversion_threads(processors);
}

/// [`ask_processors`] in this process's own window: the setting is written too.
pub(crate) fn choose_processors(processors: Option<u16>) {
    conversion_threads::choose(processors.map(usize::from));
    enginehook_settings::hub::save_conversion_threads(processors);
}

/// What the work uses of the PC now; `None`: not measured yet.
pub(crate) fn load_now() -> Option<load::Load> {
    load::now(stage_now()?.0.id == PIPELINES.id)
}

/// Ends the process when a stop was asked where no stage looks at the flag:
/// before the first one and after the last.
pub(crate) fn stop_if_asked() {
    if CANCEL.load(Relaxed) {
        println!("preparation    stopped; the next launch resumes where it left off");
        std::process::exit(0);
    }
}

/// The preparation from the start of the boot to its end; dropping it takes
/// its own window away.
pub(crate) struct Progress {
    window: Option<crate::launcher::progress_window::Shown>,
    /// The process keeps to the processors the player gives the work. Gone
    /// before the title starts.
    _kept: Kept,
}

impl Progress {
    pub(crate) fn open() -> Self {
        *BEGUN.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
        Self { window: (!link::connected()).then(crate::launcher::progress_window::open), _kept: conversion_threads::keep() }
    }

    /// The stage now running (`step` among [`STEPS`], or [`ALONE`]): its progress
    /// starts at zero.
    pub(crate) fn stage(&self, stage: Stage, step: usize) {
        boot_step::begin(stage.name);
        if step == ALONE {
            *BEGUN.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
        }
        *STAGE.lock().unwrap_or_else(PoisonError::into_inner) = Some((stage, step));
        DONE.store(0, Relaxed);
        TOTAL.store(0, Relaxed);
        INDEX.store(0, Relaxed);
        COUNT.store(0, Relaxed);
        NAME.lock().unwrap_or_else(PoisonError::into_inner).clear();
    }

    /// What to tell the player from now on, over the stages; `None`: nothing.
    pub(crate) fn note(&self, note: Option<Note>) {
        *NOTE.lock().unwrap_or_else(PoisonError::into_inner) = note;
    }

    /// The conversion's callback: atomics only (the name is a short lock).
    pub(crate) fn progress(&self, name: &str, index: usize, count: usize, done: u64, total: u64) {
        boot_step::at(name, done, total);
        DONE.store(done, Relaxed);
        TOTAL.store(total, Relaxed);
        INDEX.store(index, Relaxed);
        COUNT.store(count, Relaxed);
        if let Ok(mut have) = NAME.try_lock()
            && *have != name
        {
            name.clone_into(&mut have);
        }
    }

    /// Set when the player stopped the preparation.
    pub(crate) fn cancel_flag(&self) -> &'static AtomicBool {
        &CANCEL
    }

    /// Set when the player skipped the rest of a stage that allows it.
    pub(crate) fn skip_flag(&self) -> &'static AtomicBool {
        &SKIP
    }
}

impl Drop for Progress {
    fn drop(&mut self) {
        boot_step::end();
        drop(self.window.take());
    }
}
