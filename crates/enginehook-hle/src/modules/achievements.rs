//! Achievements, kept on this PC: nothing is sent anywhere and no account is asked.
//!
//! The title asks for its list and reports its progress through the services
//! library linked into it, which makes ordinary web requests with
//! `libHttpClient.GDK.dll` (`docs/achievements.md`). That library lets a
//! program answer the requests itself; [`client`] takes that place and
//! [`service`] answers the two forms the title uses from the file of
//! [`store`]. The work runs on the async pool, never on the title's thread.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use enginehook_host::layout;

#[cfg(windows)]
pub mod client;
pub mod service;
pub mod store;
#[cfg(test)]
mod tests;

/// Where the achievements of this run are kept, and the store once it is open.
struct Kept {
    /// The data folder.
    data: PathBuf,
    title: u32,
    numbers: store::Numbers,
    open: Option<store::Store>,
}

static KEPT: Mutex<Option<Kept>> = Mutex::new(None);
static LISTENER: OnceLock<Listener> = OnceLock::new();

/// Who knows where an unlock comes from, and who hears of it.
#[derive(Clone, Copy)]
pub struct Listener {
    /// Whether the title found what it reports of this number in a save.
    pub found: fn(u32) -> bool,
    /// Hears every achievement as it is unlocked, once it is on the disk.
    pub told: fn(store::Unlock),
}

/// Names the data folder and what the title has. Nothing is read before the
/// title asks.
pub fn keep_in(data: &Path, title: u32, numbers: store::Numbers) {
    *KEPT.lock().unwrap_or_else(|e| e.into_inner()) = Some(Kept { data: data.to_path_buf(), title, numbers, open: None });
}

/// Both of `listener` are called on a worker. Without one every unlock is the
/// game's of now, and nobody hears of it.
pub fn tell(listener: Listener) {
    let _ = LISTENER.set(listener);
}

/// What is kept now, for a page that shows it; `None`: nothing is kept in this
/// run. It only reads, and can wait for the disk: not for the title's threads.
pub fn entries() -> Option<store::Entries> {
    let kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    let kept = kept.as_ref()?;
    match &kept.open {
        Some(store) => Some(store.entries().clone()),
        // The title has not asked yet.
        None => store::read(&layout::achievements(&kept.data), Some(kept.title), kept.numbers).ok().map(|reading| reading.entries),
    }
}

/// Answers one request, on a worker: it may read and write the disk.
fn answer(request: &service::Request) -> service::Answer {
    let listener = LISTENER.get();
    let found = |id| listener.is_some_and(|listener| (listener.found)(id));
    let (answer, unlocked) = {
        let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
        match open(&mut kept) {
            Ok(store) => service::answer(store, request, found, now()),
            Err(refused) => (service::Answer::refused(refused), Vec::new()),
        }
    };
    if let Some(listener) = listener {
        unlocked.into_iter().for_each(listener.told);
    }
    answer
}

/// The store, opened at the first request; one that could not be opened is
/// tried again at the next.
fn open(kept: &mut Option<Kept>) -> Result<&mut store::Store, service::Refused> {
    let kept = kept.as_mut().ok_or(service::NOT_KEPT)?;
    if kept.open.is_none() {
        match store::Store::open(&layout::achievements(&kept.data), kept.title, kept.numbers, now()) {
            Ok(mut store) => {
                // The start moves the file of an earlier version. It leaves one
                // that such a version wrote after that: it is taken over here.
                match store.take_over(&kept.data.join(store::FILE), now()) {
                    Ok(false) => {}
                    Ok(true) => tracing::info!(known = store.entries().len(), "achievements: what an earlier version kept since is taken over"),
                    Err(why) => tracing::warn!(refusal = why.name(), "achievements: the file of an earlier version stays where it is: {why}"),
                }
                kept.open = Some(store);
            }
            Err(why) => {
                tracing::error!(refusal = why.name(), file = store::FILE, "achievements: not kept in this run: {why}");
                return Err(service::NOT_OPEN);
            }
        }
    }
    kept.open.as_mut().ok_or(service::NOT_OPEN)
}

/// Seconds since 1970, UTC.
fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
