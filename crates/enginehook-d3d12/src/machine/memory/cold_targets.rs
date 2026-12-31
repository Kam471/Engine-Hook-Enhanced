//! Large targets nobody uses are the first that Windows moves out of a small
//! card, and are the frame's own again when they are used.
//!
//! The console lays its targets over one another in one pool; here each has
//! memory of its own from its create. So what a map, a scope or one effect took
//! stays, and targets the title makes and never draws to with the settings in
//! use take room too. An 8 GB card has none for them.
//!
//! Every ten seconds: a target that was not used since its create ([`NEVER_MS`]),
//! or not for [`REST_MS`], gets the lowest residency priority
//! (`ID3D12Device1::SetResidencyPriority`). When the card is full Windows moves
//! what has the lowest priority to the PC's memory first, where the card still
//! reads it, slower. Any use gives it the frame's priority back on the thread that
//! records it. So the safety margin need not hold the frame's own targets on the
//! card, and part of it goes to the title's textures
//! ([`enginehook_core::budget::Gauge::publish_first_out`]).
//!
//! **Never `ID3D12Device::Evict`.** Until 31 December they were evicted, after
//! EH-Refined (larpiummaxima, GPL-3.0-or-later), which has it from Tequila
//! (recompdev, GPL-3.0-or-later). A shader may reach a view by its index, which
//! nothing here sees ([`super::target_use`]), and what is evicted must not be
//! read at all: two play logs of an RTX 2070 end with the card standing still in
//! the middle of a compute pass while 0.9 and 1.5 GiB of targets were evicted.
//! With a priority a use that is not seen costs time and nothing else.
//!
//! A target that was written, and never seen read through a table, may be read
//! by index in every frame: it keeps its priority. So does one with a view that
//! found no place in the table. Barriers, uploads, readbacks and the planes on
//! the screen count as uses in every build.
//!
//! Only textures that own their memory can go (`resource::alloc::heaps`,
//! `Kind::Committed`): the priority of a placed one is its heap's.
//! `ENGINEHOOK_COLD_TARGETS=0` turns it off.

use std::sync::atomic::Ordering::{Relaxed, SeqCst};
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Mutex, OnceLock, PoisonError};

use windows::Win32::Graphics::Direct3D12::{
    D3D12_RESIDENCY_PRIORITY, D3D12_RESIDENCY_PRIORITY_HIGH, D3D12_RESIDENCY_PRIORITY_MINIMUM, ID3D12Device, ID3D12Pageable, ID3D12Resource,
};
use windows::core::Interface;

/// A target without any use goes so long after its create.
const NEVER_MS: u64 = 20_000;
/// A used one goes after so long without a use.
const REST_MS: u64 = 30_000;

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
    /// It owns its memory, so it has a priority of its own.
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

    /// A use of `resource`, `tabled` through a descriptor table: it has the
    /// frame's priority when this returns.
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

    /// Lowers it with `lower` when it is [`due`](Cold::due), also after everybody
    /// can see that it goes. Under [`MOVES`].
    fn send(&self, now: u64, lower: impl FnOnce() -> bool) -> bool {
        if self.away.load(SeqCst) || !self.due(now) {
            return false;
        }
        self.away.store(true, SeqCst);
        if self.due(now) && lower() {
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
        // (Refused, it only stays among the first that Windows moves.)
        if prioritise(resource, D3D12_RESIDENCY_PRIORITY_HIGH) {
            self.away.store(false, SeqCst);
            AWAY.took(bytes);
            BACK.gave(bytes);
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
/// Held while a resource's priority changes or it is let go for good.
static MOVES: Mutex<()> = Mutex::new(());
static DEVICE: OnceLock<ID3D12Device> = OnceLock::new();
/// Marked to go first now, and used again since the start.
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

/// Bytes Windows moves out first. Where they are now only Windows knows.
pub(crate) fn away_bytes() -> u64 {
    AWAY.1.load(Relaxed)
}

fn asked_off(text: Option<&str>) -> bool {
    text.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
}

/// Starts it for `device` on a small card; answers whether it runs.
pub(crate) fn start(device: &ID3D12Device, small: bool) -> bool {
    let on = small && !asked_off(std::env::var("ENGINEHOOK_COLD_TARGETS").ok().as_deref());
    if small {
        tracing::info!(on, "cold targets: when the card is full, Windows moves large targets nobody uses first (ENGINEHOOK_COLD_TARGETS=0 turns it off)");
    }
    let on = on && DEVICE.set(device.clone()).is_ok();
    ON.store(on, SeqCst);
    on
}

/// Gives a followed resource, which is alive ([`Cold::gone`] waits), its
/// priority; answers whether Windows took it.
fn prioritise(resource: u64, priority: D3D12_RESIDENCY_PRIORITY) -> bool {
    let Some(device) = DEVICE.get() else { return false };
    let raw = resource as *mut core::ffi::c_void;
    // SAFETY: the address of a live resource, borrowed for the call; the cast
    // takes a reference of its own.
    let Some(resource) = (unsafe { ID3D12Resource::from_raw_borrowed(&raw) }) else { return false };
    resource.cast::<ID3D12Pageable>().is_ok_and(|it| crate::residency::set_priority(device, &it, priority).is_ok())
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
    if !on() {
        return done;
    }
    let now = now();
    for (cold, resource, bytes) in all {
        // One at a time: a thread that wants another one back waits for no more.
        let _moves = MOVES.lock().unwrap_or_else(PoisonError::into_inner);
        if cold.send(now, || prioritise(resource, D3D12_RESIDENCY_PRIORITY_MINIMUM)) {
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
        "large targets: {n} followed, {} MiB: never used {}, not for {} s {} (of these {} stay: their readers were not seen); the first to go {}, used again {}",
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
