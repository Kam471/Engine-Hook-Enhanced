//! Large targets nobody uses leave a small card while it is nearly full, and
//! come back when they are used again.
//!
//! The console lays its targets over one another in one pool; here each has
//! memory of its own from its create. So what a map, a scope or one effect took
//! stays, and targets the title makes and never draws to with the settings in
//! use take room too. An 8 GB card has none for them.
//!
//! From [`NEARLY_FULL`] percent of what Windows gives the game, every ten
//! seconds: a target that was not used since its create ([`NEVER_MS`]), or not
//! for [`REST_MS`], goes to the PC's memory (`ID3D12Device::Evict`). Its content
//! stays whole. Any use brings it back (`MakeResident`) on the thread that
//! records it, so before the list can run.
//!
//! After EH-Refined (larpiummaxima, GPL-3.0-or-later), which has it from Tequila
//! (recompdev, GPL-3.0-or-later). Theirs was measured on an RTX 2070: 6,064 MiB
//! of the card in use before the first round, 4,227 after it. What differs here:
//!
//! - **A use and an eviction at the same moment.** The one who evicts says so
//!   first ([`Cold::away`]) and looks at the last use again after that; the one
//!   who uses writes the time first and looks at `away` after that. One of the
//!   two always sees the other, and [`MOVES`] makes the user wait until the
//!   resource can be made resident again.
//! - **Uses that are not seen.** A shader may reach a view by its index, which
//!   nothing here sees ([`super::target_use`]). A target that was written, and
//!   never seen read through a table, may be read that way: it stays. So does
//!   one with a view that found no place in the table.
//! - Barriers, uploads, readbacks and the planes on the screen count as uses in
//!   every build.
//! - After a lost device of a run in which something was evicted the next start
//!   leaves this off ([`set_mark`]).
//!
//! Only textures that own their memory can go (`resource::alloc::heaps`,
//! `Kind::Committed`). `ENGINEHOOK_COLD_TARGETS=0` turns it off.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::{Relaxed, SeqCst};
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Mutex, OnceLock, PoisonError};

use windows::Win32::Graphics::Direct3D12::{ID3D12Device, ID3D12Pageable, ID3D12Resource};
use windows::core::Interface;

/// Percent of what Windows gives the game from which targets go.
pub const NEARLY_FULL: u64 = 88;
/// A target without any use goes so long after its create.
const NEVER_MS: u64 = 20_000;
/// A used one goes after so long without a use.
const REST_MS: u64 = 30_000;
/// How often a return to the card is tried.
const TRIES: u32 = 8;

/// What is kept of one followed resource. Times are [`now`]'s; 0: never.
#[derive(Default)]
pub(super) struct Cold {
    made: AtomicU64,
    used: AtomicU64,
    /// The last time a view of it was made or copied: no use, but whoever does
    /// that is about to use it.
    viewed: AtomicU64,
    /// It was seen read, or written unordered, through a descriptor table.
    tabled: AtomicBool,
    /// A view of it has no place in the table: its uses may not be seen.
    hidden: AtomicBool,
    /// It owns its memory: evicting it gives the memory back.
    own: AtomicBool,
    away: AtomicBool,
}

impl Cold {
    pub(super) const fn new() -> Self {
        Self {
            made: AtomicU64::new(0),
            used: AtomicU64::new(0),
            viewed: AtomicU64::new(0),
            tabled: AtomicBool::new(false),
            hidden: AtomicBool::new(false),
            own: AtomicBool::new(false),
            away: AtomicBool::new(false),
        }
    }

    pub(super) fn start(&self, own: bool) {
        for word in [&self.used, &self.viewed] {
            word.store(0, SeqCst);
        }
        for flag in [&self.tabled, &self.hidden, &self.away] {
            flag.store(false, SeqCst);
        }
        self.made.store(now(), SeqCst);
        self.own.store(own, SeqCst);
    }

    #[inline]
    pub(super) fn viewed(&self) {
        self.viewed.store(now(), SeqCst);
    }

    #[inline]
    pub(super) fn hide(&self) {
        self.hidden.store(true, SeqCst);
    }

    /// A use of `resource`, `tabled` through a descriptor table: it is on the
    /// card when this returns.
    #[inline]
    pub(super) fn used(&self, resource: u64, bytes: u64, tabled: bool) {
        self.note(tabled);
        if self.away.load(SeqCst) {
            self.bring_back(resource, bytes);
        }
    }

    #[inline]
    fn note(&self, tabled: bool) {
        let now = now();
        if self.used.load(SeqCst) != now {
            self.used.store(now, SeqCst);
        }
        if tabled && !self.tabled.load(Relaxed) {
            self.tabled.store(true, SeqCst);
        }
    }

    /// Whether it has rested long enough and may go.
    fn due(&self, now: u64) -> bool {
        let since = |at: &AtomicU64| now.saturating_sub(at.load(SeqCst));
        if !self.own.load(SeqCst) || self.hidden.load(SeqCst) || since(&self.viewed) < NEVER_MS {
            return false;
        }
        match self.used.load(SeqCst) {
            0 => since(&self.made) >= NEVER_MS,
            _ => self.tabled.load(SeqCst) && since(&self.used) >= REST_MS,
        }
    }

    /// Written, resting, and its readers were never seen: it stays.
    fn unread(&self, now: u64) -> bool {
        let used = self.used.load(SeqCst);
        self.own.load(SeqCst) && used != 0 && now.saturating_sub(used) >= REST_MS && (self.hidden.load(SeqCst) || !self.tabled.load(SeqCst))
    }

    /// Takes it off the card with `evict` when it is [`due`](Cold::due), also
    /// after everybody can see that it goes. Under [`MOVES`].
    fn send(&self, now: u64, evict: impl FnOnce() -> bool) -> bool {
        if self.away.load(SeqCst) || !self.due(now) {
            return false;
        }
        self.away.store(true, SeqCst);
        if self.due(now) && evict() {
            return true;
        }
        self.away.store(false, SeqCst);
        false
    }

    #[cold]
    fn bring_back(&self, resource: u64, bytes: u64) {
        let _moves = MOVES.lock().unwrap_or_else(PoisonError::into_inner);
        if !self.away.load(SeqCst) {
            return;
        }
        let Some(device) = DEVICE.get() else { return };
        for attempt in 1..=TRIES {
            match pageable(resource, |it| unsafe { device.MakeResident(&[Some(it)]) }) {
                Ok(()) => {
                    self.away.store(false, SeqCst);
                    AWAY.took(bytes);
                    BACK.gave(bytes);
                    return;
                }
                Err(error) if attempt == TRIES => tracing::error!(
                    hresult = format_args!("{:#010x}", error.code().0),
                    bytes,
                    "cold targets: Windows does not bring a target back to the card"
                ),
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(2)),
            }
        }
    }

    /// The resource goes for good: nobody moves it after this.
    pub(super) fn gone(&self, bytes: u64) {
        let _moves = MOVES.lock().unwrap_or_else(PoisonError::into_inner);
        if self.away.swap(false, SeqCst) {
            AWAY.took(bytes);
        }
        self.own.store(false, SeqCst);
    }
}

/// How many, and their bytes.
struct Sum(AtomicU64, AtomicU64);

impl Sum {
    fn gave(&self, bytes: u64) {
        self.0.fetch_add(1, Relaxed);
        self.1.fetch_add(bytes, Relaxed);
    }

    fn took(&self, bytes: u64) {
        self.0.fetch_sub(1, Relaxed);
        self.1.fetch_sub(bytes, Relaxed);
    }

    fn text(&self) -> String {
        format!("{} ({} MiB)", self.0.load(Relaxed), self.1.load(Relaxed) >> 20)
    }
}

static ON: AtomicBool = AtomicBool::new(false);
/// Held while a resource goes, comes back or is let go for good.
static MOVES: Mutex<()> = Mutex::new(());
static DEVICE: OnceLock<ID3D12Device> = OnceLock::new();
/// On the PC's side now, and brought back since the start.
static AWAY: Sum = Sum(AtomicU64::new(0), AtomicU64::new(0));
static BACK: Sum = Sum(AtomicU64::new(0), AtomicU64::new(0));
/// Milliseconds, written by the reserve thread a few times a second: a use
/// reads no clock. The same thread judges the times.
static NOW: AtomicU64 = AtomicU64::new(1);

#[inline]
fn now() -> u64 {
    NOW.load(SeqCst)
}

/// The time for the uses that follow. The reserve thread, every round.
pub(crate) fn tick(now_ms: u64) {
    NOW.store(now_ms.max(1), SeqCst);
}

#[inline(always)]
pub(crate) fn on() -> bool {
    ON.load(Relaxed)
}

/// Bytes that are on the PC's side now.
pub(crate) fn away_bytes() -> u64 {
    AWAY.1.load(Relaxed)
}

fn asked_off(text: Option<&str>) -> bool {
    text.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
}

/// Starts it for `device` on a small card; answers whether it runs.
pub(crate) fn start(device: &ID3D12Device, small: bool) -> bool {
    let marked = MARK.get().is_some_and(|mark| mark.is_file());
    let on = small && !marked && !asked_off(std::env::var("ENGINEHOOK_COLD_TARGETS").ok().as_deref());
    if small {
        tracing::info!(
            on,
            off_after_a_lost_device = marked,
            "cold targets: large targets nobody uses leave a nearly full card (ENGINEHOOK_COLD_TARGETS=0 turns it off)"
        );
    }
    let on = on && DEVICE.set(device.clone()).is_ok();
    ON.store(on, SeqCst);
    on
}

/// The file whose presence keeps this off. It is written when the device is
/// lost in a run that evicted something: whether that was the reason is not
/// known, and the next run must not end the same way.
static MARK: OnceLock<PathBuf> = OnceLock::new();
const MARK_TEXT: &str = "The graphics card was lost in a run in which EngineHook had moved unused images off it to save video memory.\r\n\
    Whether that was the reason is not known, so it stays off from now on.\r\n\
    Delete this file to try it again.\r\n";

/// Names it, in the data folder; before the device is made.
pub fn set_mark(data: &Path) {
    let _ = MARK.set(data.join("cold-targets-off.txt"));
}

/// The device is lost.
pub(crate) fn device_lost() {
    if on()
        && AWAY.0.load(Relaxed) + BACK.0.load(Relaxed) != 0
        && let Some(mark) = MARK.get()
    {
        let written = std::fs::write(mark, MARK_TEXT).is_ok();
        tracing::warn!(written, away = AWAY.text(), brought_back = BACK.text(), "cold targets: off from the next start on");
    }
}

/// `act` on a followed resource, which is alive: [`Cold::gone`] waits.
fn pageable<R>(resource: u64, act: impl FnOnce(ID3D12Pageable) -> windows::core::Result<R>) -> windows::core::Result<R> {
    let raw = resource as *mut core::ffi::c_void;
    // SAFETY: the address of a live resource, borrowed for the call; the cast
    // takes a reference of its own.
    let resource = unsafe { ID3D12Resource::from_raw_borrowed(&raw) }.ok_or_else(windows::core::Error::empty)?;
    act(resource.cast()?)
}

/// What one round did, and what it left.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Round {
    pub gone: u64,
    pub bytes: u64,
}

/// One round over `all` (the entry, its resource, its bytes). The reserve thread.
pub(super) fn round<'a>(all: impl Iterator<Item = (&'a Cold, u64, u64)>) -> Round {
    let mut done = Round::default();
    let Some(device) = DEVICE.get().filter(|_| on()) else { return done };
    let now = now();
    for (cold, resource, bytes) in all {
        // One at a time: a thread that wants another one back waits for no more.
        let _moves = MOVES.lock().unwrap_or_else(PoisonError::into_inner);
        if cold.send(now, || pageable(resource, |it| unsafe { device.Evict(&[Some(it)]) }).is_ok()) {
            AWAY.gave(bytes);
            done.gone += 1;
            done.bytes += bytes;
        }
    }
    done
}

/// The minute's line; `all` as in [`round`].
pub(super) fn line<'a>(all: impl Iterator<Item = (&'a Cold, u64, u64)>) -> String {
    let now = now();
    let (mut n, mut whole, mut never, mut resting, mut unread) = (0u64, 0u64, 0u64, 0u64, 0u64);
    for (cold, _, bytes) in all {
        n += 1;
        whole += bytes;
        let used = cold.used.load(SeqCst);
        if used == 0 {
            never += bytes;
        } else if now.saturating_sub(used) >= REST_MS {
            resting += bytes;
        }
        if cold.unread(now) {
            unread += bytes;
        }
    }
    let mib = |bytes: u64| bytes >> 20;
    format!(
        "large targets: {n} followed, {} MiB: never used {}, not for {} s {} (of these {} stay: their readers were not seen); off the card now {}, brought back {}",
        mib(whole),
        mib(never),
        REST_MS / 1_000,
        mib(resting),
        mib(unread),
        AWAY.text(),
        BACK.text()
    )
}

#[cfg(test)]
#[path = "tests/cold_targets.rs"]
mod tests;
