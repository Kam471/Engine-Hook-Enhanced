//! Whether the pipelines are prepared, answered from files and DXGI before any
//! device is made.
//!
//! The preparation ([`super::precreate`]'s walk) runs in a process that ends:
//! what the driver touched while compiling goes with it. The game asks here
//! first and only starts that process when the answer names something missing
//! ([`Unprepared`]).
//!
//! The answer is the mark of the last finished walk ([`super::marks`]): it names
//! the adapter the device will be made on and its driver, the walk key (stages,
//! single programs, root derivation), the derivation code and the screen effects
//! left out. Another generation of the driver's cache takes the marks away
//! first ([`super::super::prepare_driver_cache`]).
//!
//! The mark says that a walk ended, not what it made: that is in the prepared
//! log, record by record ([`pipeline_logs::Prepared::made`]). A log that names no
//! record of this build is an earlier version's, or was written anew by one: the
//! walk is asked for once more ([`Unprepared::Unlinked`]). It rebuilds every
//! record for its driver key and asks the driver only for what the log does not
//! say it made, so it is short. Pipelines the driver compiled in play after a walk
//! ask for the next one ([`super::played`], [`Unprepared::Played`]).
//!
//! A mark stands for what the driver has in its own cache. When that was emptied
//! ([`super::driver_held`]) the mark goes, and the preparation is done as for a new
//! build.

use std::path::{Path, PathBuf};

use enginehook_cache::pipeline_logs::{self, Answer};
use enginehook_cache::{CACHE_IO, sets};
use enginehook_contract::refusal::Refusal;

use super::disk::{AdapterId, driver_of, library_dir, stage_set, walk_key};
use super::precompile::missing;
use super::driver_held::{Files, Held};
use super::super::make::driver_key::DriverKey;
use super::precreate::refused::Refused;
use super::precreate::{attempts, derive, unmade};
use super::marks::{self, Mark, State};
use super::old_sets::libraries;
use super::super::{Effects, prepare::folders};
use crate::device::AdapterRequest;
use crate::error::{Error, Result, Step};

/// What is missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unprepared {
    /// The mark is another driver's.
    OtherDriver,
    /// No walk of this build over the whole list has finished here, or the last
    /// one that began did not end: a first start, another shader set, a new or
    /// emptied driver cache, a preparation that was stopped.
    NotWalked,
    /// Walked by other derivation code, or for other screen effects.
    OtherInputs,
    /// The translated shaders are gone.
    NoShaders,
    /// The last walk met listed pipelines without a stage, and nobody has
    /// looked for it since.
    StagesMissing,
    /// The driver's own cache was emptied since the last one.
    DriverEmptied,
    /// The driver had no room for some of the pipelines in the last walk.
    Unmade,
    /// The last walk did not write down which listed pipelines it made: an earlier
    /// version's did not.
    Unlinked,
    /// The driver compiled many pipelines while the title played, after the last walk
    /// ([`super::played`]).
    Played,
}

impl Unprepared {
    /// The reason in a line of the log.
    pub const fn text(self) -> &'static str {
        match self {
            Unprepared::OtherDriver => "the last preparation was under another driver",
            Unprepared::NotWalked => "none has ended yet for this build, driver and card",
            Unprepared::OtherInputs => "the screen effects or the derived pipelines changed",
            Unprepared::NoShaders => "the shaders are not translated",
            Unprepared::StagesMissing => "listed pipelines lacked a shader",
            Unprepared::DriverEmptied => "the driver's shader cache was emptied since the last one",
            Unprepared::Unmade => "the driver had no memory left for some pipelines",
            Unprepared::Unlinked => "the last one did not say which pipelines it made; what the driver has is not compiled again",
            Unprepared::Played => "pipelines were compiled while the game ran since the last one",
        }
    }
}

fn io<E>(_: E) -> Error {
    Error::Unsupported { step: Step::Pipeline, shape: "pipeline-cache-io" }
}

/// In the pipelines' folder: it was taken over from another program, for which
/// the driver compiled them. The next preparation makes them for this one.
pub const TAKEN_OVER: &str = "taken-over";

/// The preparation of one game data folder for the adapter the game will use.
pub struct Preparation {
    root: PathBuf,
    dir: PathBuf,
    adapter: AdapterId,
    /// The driver's cache was emptied: found at the start.
    emptied: bool,
}

impl Preparation {
    /// Settles the folder and the driver cache's generation under `root`, as the
    /// device's opening does ([`super::super::prepare_driver_cache`]), and
    /// looks for the adapter of `request`. No device is made.
    ///
    /// Refusals: those of [`super::super::prepare_driver_cache`], and the DXGI steps.
    pub fn of(root: &Path, request: AdapterRequest) -> Result<Self> {
        super::super::prepare_driver_cache(root, false)?;
        let mut preparation = Self { root: root.to_owned(), dir: library_dir(root)?, adapter: AdapterId::chosen(request)?, emptied: false };
        preparation.emptied = preparation.driver_emptied()?;
        Ok(preparation)
    }

    /// Whether the driver no longer has what the last walk had it compile. Then
    /// that walk's mark goes, and with it what the prepared log says was made.
    fn driver_emptied(&self) -> Result<bool> {
        let mark = self.mark();
        if taken_over(&self.dir, &mark, || pipeline_logs::forget_made(&folders::store(&self.root), &driver_of(&self.adapter)))? {
            return Ok(false);
        }
        // Without a mark the walk is asked for anyway.
        let Some(marked) = mark.written() else { return Ok(false) };
        let Some(files) = Files::now() else {
            tracing::info!("pipeline: whether the driver still has the prepared pipelines is not known here: only the AMD build knows the name of its cache files");
            return Ok(false);
        };
        let held = files.held(&self.dir, marked);
        match held {
            Held::There => files.note(&self.dir),
            Held::Unknown(why) => tracing::info!(why, "pipeline: whether the driver still has the prepared pipelines is not known: nothing is prepared for it"),
            Held::Gone(why) => {
                tracing::warn!(reason = "pipeline-driver-emptied", why, "pipeline: the driver's shader cache was emptied; the pipelines are prepared again");
                // On a failure the walk still finds it out by itself, later.
                if let Err(refusal) = pipeline_logs::forget_made(&folders::store(&self.root), &driver_of(&self.adapter)) {
                    tracing::warn!(refusal = refusal.name(), "pipeline: what the driver had is still on record");
                }
                // Last: a start that ends before this finds the cache emptied again.
                mark.begin().map_err(io)?;
                files.note(&self.dir);
            }
        }
        Ok(matches!(held, Held::Gone(_)))
    }

    /// What is missing for a game that leaves `left_out` out; `None`: nothing.
    pub fn unprepared(&self, left_out: Effects) -> Result<Option<Unprepared>> {
        // Without its lock: another process may have the store open.
        let set = sets::read(&folders::store(&self.root), stage_set()).map_err(io)?;
        let lacking = set.map(|set| set.note(missing::NOTE).is_some_and(missing::says_due));
        let mark = mark(&self.dir, &self.adapter, left_out);
        // One that cannot be read is found out by the walk, which opens it to write.
        let log = || {
            let Ok(log) = self.log() else { return Log { linked: false, played: false } };
            let played = super::played::due(mark.path(), &log);
            if let Some(pipelines) = played {
                tracing::info!(pipelines, "pipeline: compiled while the game ran since the last preparation");
            }
            Log { linked: log.walked(super::disk::walk_tag()), played: played.is_some() }
        };
        let missing = look(&mark, lacking, log).map_err(io)?;
        Ok(missing.map(|why| if self.emptied && why == Unprepared::NotWalked { Unprepared::DriverEmptied } else { why }))
    }

    /// What the driver was asked to compile, by its log.
    fn log(&self) -> std::io::Result<pipeline_logs::Prepared> {
        pipeline_logs::Prepared::read(&folders::store(&self.root), &driver_of(&self.adapter))
    }

    /// A preparation ended whole: the pipelines compiled in play that it could not
    /// take over ask for no other ([`super::played`]).
    pub fn settled(&self) {
        let settled = self.log().and_then(|log| super::played::settle(self.mark().path(), &log));
        if let Err(error) = settled {
            tracing::warn!(%error, "pipeline: what the preparation left is not written down; the next start prepares again");
        }
    }

    /// The bytes the walk of a child has written about its attempts: they grow
    /// while it makes pipelines.
    pub fn attempts(&self) -> u64 {
        std::fs::metadata(attempts::path_of(self.mark().path())).map_or(0, |file| file.len())
    }

    /// The pipelines the walk of process `pid` began and did not end.
    pub fn unfinished(&self, pid: u32) -> Vec<u128> {
        attempts::unfinished(self.mark().path(), pid).iter().map(|open| open.recipe).collect()
    }

    /// Leaves out of every later walk what the walk of process `pid`, which is gone,
    /// `hung` or crashed in while it made `recipe`: the pipeline by its driver key,
    /// for this driver; one the driver was not asked for yet by its recipe, for this
    /// build, whose own code it was. The title's create of it is not changed.
    pub fn refuse(&self, pid: u32, recipe: u128, hung: bool) {
        let mark = self.mark();
        let Some(DriverKey(key)) = attempts::unfinished(mark.path(), pid).iter().find(|open| open.recipe == recipe).and_then(|open| open.key) else {
            tracing::warn!(recipe = %format_args!("{recipe:032x}"), hung, "pipeline: the walk ended before the driver was asked; this build leaves the pipeline out");
            Refused::open(mark.path(), mark.tag()).add(&[recipe]);
            return;
        };
        let answer = if hung { Answer::TimedOut } else { Answer::Crashed };
        if let Err(refusal) = pipeline_logs::answered(&folders::store(&self.root), &driver_of(&self.adapter), key, &answer) {
            tracing::warn!(refusal = refusal.name(), key = %format_args!("{key:032x}"), ?answer, "pipeline: what the driver died in is not written down; the next preparation asks for it again");
        }
    }

    /// The mark of this build on this adapter, for the files beside it.
    fn mark(&self) -> Mark {
        mark(&self.dir, &self.adapter, Effects::NONE)
    }
}

/// Whether the preparation of a folder taken over from another program is asked
/// for ([`TAKEN_OVER`]): then the mark goes, and by `forget` what the prepared
/// log says was made. Whether the driver keeps its cache per program is not known
/// here; what it has already it finds again without compiling it. Asked once.
fn taken_over(dir: &Path, mark: &Mark, forget: impl FnOnce() -> std::result::Result<(), enginehook_contract::refusal::Refusal>) -> Result<bool> {
    let request = dir.join(TAKEN_OVER);
    if !request.exists() {
        return Ok(false);
    }
    tracing::info!("pipeline: this folder began with another program's; its listed pipelines are prepared for this one");
    if let Err(refusal) = forget() {
        tracing::warn!(refusal = refusal.name(), "pipeline: what the other program had made is still on record");
    }
    mark.begin().map_err(io)?;
    // Last: a start that ends before this does it all again.
    if let Err(why) = std::fs::remove_file(&request) {
        tracing::warn!(%why, "pipeline: the next start prepares the pipelines again");
    }
    Ok(true)
}

/// What a walk covers beyond the walk key.
fn inputs(left_out: Effects) -> String {
    format!("derive = {}\n{LEFT_OUT}{}\n", derive::identity(), left_out.bits())
}

/// The line of a mark that says which screen effects the preparation was without.
const LEFT_OUT: &str = "left_out = ";

/// The screen effects that this build's finished preparations of the game data folder
/// `root` left out, by their marks and not by the settings of today: of several cards,
/// what any of them left out. `None` when no preparation is known to have ended. Reads only.
pub(in crate::pipeline) fn left_out(root: &Path) -> std::result::Result<Option<Effects>, Refusal> {
    let Some(dir) = libraries(root)? else { return Ok(None) };
    let covered = marks::covered(&dir, &walk_key()).map_err(|_| CACHE_IO)?;
    let bits = covered.iter().filter_map(|text| text.lines().find_map(|line| line.strip_prefix(LEFT_OUT))?.parse::<u8>().ok());
    Ok(bits.reduce(|all, one| all | one).map(Effects::from_bits))
}

/// The mark of this build in `dir` on `adapter`, for a game that leaves
/// `left_out` out.
pub(in crate::pipeline) fn mark(dir: &Path, adapter: &AdapterId, left_out: Effects) -> Mark {
    Mark::of(dir, &adapter.stem(), adapter.tag(), &walk_key(), &inputs(left_out))
}

/// What [`look`] asks of the prepared log.
struct Log {
    /// It names records of this build.
    linked: bool,
    /// Many pipelines were compiled in play since the last walk.
    played: bool,
}

/// The answer of [`Preparation::unprepared`] from its files alone. `lacking`:
/// whether this build's shader set notes stages nobody has looked for; `None`
/// without such a set. `log`: what the prepared log says, asked only when nothing
/// else is missing.
fn look(mark: &Mark, lacking: Option<bool>, log: impl FnOnce() -> Log) -> std::result::Result<Option<Unprepared>, Refusal> {
    Ok(match mark.state()? {
        State::None => Some(Unprepared::NotWalked),
        State::OtherDriver => Some(Unprepared::OtherDriver),
        State::OtherInputs => Some(Unprepared::OtherInputs),
        State::Finished => match lacking {
            None => Some(Unprepared::NoShaders),
            Some(true) => Some(Unprepared::StagesMissing),
            Some(false) if unmade::due(mark.path()).is_some() => Some(Unprepared::Unmade),
            Some(false) => match log() {
                Log { linked: false, .. } => Some(Unprepared::Unlinked),
                Log { played: true, .. } => Some(Unprepared::Played),
                Log { .. } => None,
            },
        },
    })
}

#[cfg(test)]
#[path = "tests/preparation.rs"]
mod tests;
