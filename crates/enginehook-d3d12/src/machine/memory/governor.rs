//! Keeps room for the next allocation before Windows moves the game's memory
//! out of the card.
//!
//! DXGI's budget says what Windows *plans* for the game. It does not say what
//! all programs hold on the card now, nor that Windows already moved some of
//! the game's heaps to system memory, where the card reads them over the PCIe
//! link and frames stutter. The graphics kernel counts both
//! (`D3DKMTQueryStatistics`, WDDM 3.1). From them comes a ceiling: the smaller
//! of Windows' budget and 95 % of the card less what other programs hold. The
//! title's streaming limit follows it ([`budget`]), so textures nobody uses go
//! first and nothing has to be moved.
//!
//! The ceiling goes down at once and comes back after [`CALM_MS`] without
//! pressure, so the limit does not swing. Under pressure that lasts it comes
//! back after [`STEADY_MS`] of readings that all ask for more: a card the game
//! fills is under pressure for the whole session, and one low reading would
//! otherwise be its limit until the end. It changes no quality setting and no
//! texture the title asks for.
//!
//! Adapted from LarpSandwich Native's governor and residency reader
//! (MochaMishu, GPL-3.0-or-later) as Tequila v1.0.0 has them. Theirs feeds that
//! renderer's own caches; here the title's gauge and the allocator's empty
//! blocks take their place, and the reserve is the gauge's own margin.
//!
//! It runs on cards of 8 GB and less (after EH-Refined), where it takes back at
//! most [`BACK_MOST_SMALL`] for what Windows moved out. Elsewhere it is off
//! unless `ENGINEHOOK_MEMORY_GOVERNOR=1` (or `LARP_MEMORY_GOVERNOR=1`)
//! asks for it (`0` turns it off everywhere); without it the budget is Windows' own, as in EngineHook 3.2.
//! What Windows moved out often stays out while nothing reads it, and so long
//! the limit stays up to 1 GiB lower: players with 10 and 12 GB cards reported
//! textures that never came back after a death or a change of scene. Nothing is
//! done on a card without memory of its own, on several linked cards, or where
//! Windows does not know the counters.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

use windows::Wdk::Graphics::Direct3D::{
    D3DKMTQueryStatistics, D3DKMT_MEMORY_SEGMENT_GROUP_LOCAL, D3DKMT_QUERYSTATISTICS, D3DKMT_QUERYSTATISTICS_0,
    D3DKMT_QUERYSTATISTICS_PROCESS_SEGMENT_GROUP2, D3DKMT_QUERYSTATISTICS_QUERY_PROCESS_SEGMENT_GROUP2,
    D3DKMT_QUERYSTATISTICS_QUERY_SEGMENT_GROUP_USAGE, D3DKMT_QUERYSTATISTICS_RESULT, D3DKMT_QUERYSTATISTICS_SEGMENT_GROUP_USAGE,
    D3DKMT_QUERYSTATISTICS_TYPE,
};
use windows::Win32::Foundation::{HANDLE, LUID};
use windows::Win32::Graphics::Direct3D12::{D3D12_FEATURE_ARCHITECTURE, D3D12_FEATURE_DATA_ARCHITECTURE, ID3D12Device};
use windows::Win32::System::Threading::GetCurrentProcess;

use super::memory_line::gib;

const MIB: u64 = 1 << 20;
/// How often the kernel is asked: two calls of a few microseconds.
const EVERY_MS: u64 = 200;
/// Asked again after a refusal.
const RETRY_MS: u64 = 30_000;
/// How long there must be no pressure before the ceiling rises.
const CALM_MS: u64 = 750;
/// How long every reading must ask for more before the ceiling rises under
/// pressure. The reading already leaves out what Windows moved out
/// ([`ceiling`]), so it is the ceiling the pressure itself asks for.
const STEADY_MS: u64 = 5_000;
/// Memory Windows moved out: from here on the title gives back as much again,
/// so that it finds a place on the card.
const MOVED: u64 = 8 * MIB;
/// The most the title's limit goes down for that.
const BACK_MOST: u64 = 1 << 30;
/// On a small card, where it runs unasked: what Windows moved out often stays
/// out for good, and textures need the room more than that needs a place.
const BACK_MOST_SMALL: u64 = 256 * MIB;
/// Less room than this under the ceiling is pressure.
const NEAR: u64 = 400 * MIB;
/// Empty blocks are asked back at most this often.
const GIVE_BACK_MS: u64 = 5_000;
/// Smaller changes of the ceiling are not published.
const STEP: u64 = 32 * MIB;

/// What the kernel says of the card's own memory.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Local {
    /// What the game asked to have on the card, and the part Windows moved out.
    requested: u64,
    moved: u64,
    /// What all programs have there, the game's part included.
    all: u64,
}

impl Local {
    /// `None` for figures that do not fit together: the two answers are not
    /// from the same moment.
    fn of(requested: u64, moved: [u64; 5], all: u64) -> Option<Local> {
        let moved = moved.into_iter().try_fold(0u64, u64::checked_add)?;
        (requested != 0 && all != 0 && requested.checked_sub(moved)? <= all).then_some(Local { requested, moved, all })
    }

    const fn here(self) -> u64 {
        self.requested - self.moved
    }
}

fn read(adapter: LUID) -> Result<Option<Local>, i32> {
    let ask = |what: D3DKMT_QUERYSTATISTICS_TYPE, process: HANDLE, of: D3DKMT_QUERYSTATISTICS_0| -> Result<D3DKMT_QUERYSTATISTICS_RESULT, i32> {
        let mut query = D3DKMT_QUERYSTATISTICS { Type: what, AdapterLuid: adapter, hProcess: process, Anonymous: of, ..Default::default() };
        // SAFETY: a whole query of ours; the kernel writes its answer into it,
        // though the declaration takes a const pointer.
        let status = unsafe { D3DKMTQueryStatistics(&raw mut query) };
        if status.0 < 0 { Err(status.0) } else { Ok(query.QueryResult) }
    };
    const LOCAL: u16 = D3DKMT_MEMORY_SEGMENT_GROUP_LOCAL.0 as u16;
    let ours = ask(
        D3DKMT_QUERYSTATISTICS_PROCESS_SEGMENT_GROUP2,
        // SAFETY: the pseudo handle of this process.
        unsafe { GetCurrentProcess() },
        D3DKMT_QUERYSTATISTICS_0 {
            QueryProcessSegmentGroup2: D3DKMT_QUERYSTATISTICS_QUERY_PROCESS_SEGMENT_GROUP2 { PhysicalAdapterIndex: 0, SegmentGroup: LOCAL },
        },
    )?;
    let total = ask(
        D3DKMT_QUERYSTATISTICS_SEGMENT_GROUP_USAGE,
        HANDLE::default(),
        D3DKMT_QUERYSTATISTICS_0 {
            QuerySegmentGroupUsage: D3DKMT_QUERYSTATISTICS_QUERY_SEGMENT_GROUP_USAGE { PhysicalAdapterIndex: 0, SegmentGroup: LOCAL },
        },
    )?;
    // SAFETY: the kernel answered the two queries: integers only.
    let (ours, all) = unsafe { (ours.ProcessSegmentGroupInformation, total.SegmentGroupUsageInformation.AllocatedBytes) };
    Ok(Local::of(ours.Requested, ours.Demoted, all))
}

/// What Windows moved out that somebody may miss: `first` bytes were marked to
/// go first ([`super::cold_targets`]), and nobody waits for those.
const fn unwanted(moved: u64, first: u64) -> u64 {
    moved.saturating_sub(first)
}

/// What the game may hold of a card of `card` bytes, with Windows' own budget:
/// never more than that, and never less than half of it, whatever others hold.
/// `pushed`: the part of what Windows moved out that is wanted back ([`unwanted`]).
fn ceiling(card: u64, budget: u64, local: Local, pushed: u64, back_most: u64) -> Option<u64> {
    if budget == 0 || local.all > card {
        return None;
    }
    let others = local.all.checked_sub(local.here())?;
    let fits = (card / 20 * 19).saturating_sub(others);
    let back = if pushed >= MOVED { pushed.min(back_most) } else { 0 };
    Some(budget.min(fits).saturating_sub(back).max(budget / 2))
}

/// The ceiling in force, and since when nothing pressed.
#[derive(Debug, Default)]
struct Rule {
    now: u64,
    calm_since: Option<u64>,
    /// Since when every reading asks for more than the ceiling, pressure or not.
    more_since: Option<u64>,
    /// Memory was moved out, or little is left.
    tight: bool,
}

impl Rule {
    /// Takes one reading; answers whether the published ceiling changes.
    fn step(&mut self, now_ms: u64, wanted: u64, used: u64, moved: u64) -> bool {
        self.tight = moved >= MOVED || wanted.saturating_sub(used) < NEAR;
        if self.now == 0 || wanted + STEP <= self.now || (wanted < self.now && self.tight) {
            // Down at once.
            let changed = self.now != wanted;
            (self.now, self.calm_since, self.more_since) = (wanted, None, None);
            return changed;
        }
        if wanted < self.now + STEP {
            (self.calm_since, self.more_since) = (None, None);
            return false;
        }
        let steady = now_ms.saturating_sub(*self.more_since.get_or_insert(now_ms)) >= STEADY_MS;
        if self.tight {
            self.calm_since = None;
        }
        let calm = !self.tight && now_ms.saturating_sub(*self.calm_since.get_or_insert(now_ms)) >= CALM_MS;
        if !calm && !steady {
            return false;
        }
        (self.now, self.calm_since, self.more_since) = (wanted, None, None);
        true
    }
}

/// The ceiling the gauge follows; `u64::MAX`: none.
static CEILING: AtomicU64 = AtomicU64::new(u64::MAX);
static NEWS: AtomicBool = AtomicBool::new(false);
/// Bytes Windows had moved out at the last reading.
static MOVED_OUT: AtomicU64 = AtomicU64::new(0);

/// Windows' `budget` as the gauge is to take it: under the governor's ceiling,
/// but never so low that the title would be told of no memory at all.
pub(crate) fn budget(budget: u64) -> u64 {
    let capped = budget.min(CEILING.load(Relaxed));
    if enginehook_core::budget::GAUGE.engine_budget(capped) == 0 { budget } else { capped }
}

/// Whether the ceiling changed since the last ask.
#[inline]
pub(crate) fn came() -> bool {
    NEWS.load(Relaxed) && NEWS.swap(false, Relaxed)
}

/// `; Windows moved out 120 MiB` for the minute's line; nothing without any.
pub(crate) fn text(out: &mut String) {
    use std::fmt::Write as _;
    let (moved, ceiling) = (MOVED_OUT.load(Relaxed), CEILING.load(Relaxed));
    if ceiling != u64::MAX {
        let _ = write!(out, "; governor: ceiling {:.1} GiB, moved out by Windows {} MiB", gib(ceiling), moved >> 20);
    }
}

fn on(text: Option<&str>) -> bool {
    text.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true" | "yes"))
}

/// What the player said, else whether the card is a small one.
fn wanted() -> bool {
    let said = std::env::var("ENGINEHOOK_MEMORY_GOVERNOR").or_else(|_| std::env::var("LARP_MEMORY_GOVERNOR")).ok();
    said.map_or_else(|| enginehook_core::budget::GAUGE.small_card(), |said| on(Some(&said)))
}

/// The reader, on the heap reserve thread.
pub(crate) struct Governor {
    adapter: LUID,
    card: u64,
    next: u64,
    next_give_back: u64,
    rule: Rule,
    said_tight: bool,
}

impl Governor {
    /// `None`: not asked for, or a card it is not for.
    pub(crate) fn new(device: &ID3D12Device, card: Option<u64>) -> Option<Governor> {
        if !wanted() {
            tracing::info!("memory governor: off, Windows' budget counts alone (ENGINEHOOK_MEMORY_GOVERNOR=1 turns it on)");
            return None;
        }
        let card = card.filter(|bytes| *bytes != 0)?;
        let mut kind = D3D12_FEATURE_DATA_ARCHITECTURE::default();
        // SAFETY: a live device, and a live structure of the size passed.
        let (nodes, asked) = unsafe {
            (
                device.GetNodeCount(),
                device.CheckFeatureSupport(
                    D3D12_FEATURE_ARCHITECTURE,
                    (&raw mut kind).cast(),
                    size_of::<D3D12_FEATURE_DATA_ARCHITECTURE>() as u32,
                ),
            )
        };
        if nodes != 1 || asked.is_err() || kind.UMA.as_bool() {
            tracing::info!(nodes, shared_memory = kind.UMA.as_bool(), "memory governor: not for this card, Windows' budget counts alone");
            return None;
        }
        // SAFETY: a live device; reads only.
        let adapter = unsafe { device.GetAdapterLuid() };
        Some(Governor { adapter, card, next: 0, next_give_back: 0, rule: Rule::default(), said_tight: false })
    }

    /// One round. `budget`: what Windows gives now, asked only when a reading is
    /// due; its answer is the budget and the use. Answers whether empty blocks
    /// are to be given back.
    pub(crate) fn tick(&mut self, now_ms: u64, budget: impl FnOnce() -> Option<(u64, u64)>) -> bool {
        if now_ms < self.next {
            return false;
        }
        self.next = now_ms + EVERY_MS;
        let local = match read(self.adapter) {
            Ok(local) => local,
            Err(status) => {
                // Windows before WDDM 3.1 does not know the two queries.
                static SAID: std::sync::Once = std::sync::Once::new();
                SAID.call_once(|| tracing::info!("memory governor: this Windows has no such counters ({status:#x}), its budget counts alone"));
                self.next = now_ms + RETRY_MS;
                self.release();
                return false;
            }
        };
        // A torn pair of answers says nothing: the last ceiling stays.
        let Some(local) = local else { return false };
        let Some((budget, used)) = budget() else { return false };
        MOVED_OUT.store(local.moved, Relaxed);
        let back_most = if enginehook_core::budget::GAUGE.small_card() { BACK_MOST_SMALL } else { BACK_MOST };
        let pushed = unwanted(local.moved, super::cold_targets::away_bytes());
        let Some(wanted) = ceiling(self.card, budget, local, pushed, back_most) else {
            self.release();
            return false;
        };
        let used = used.max(local.requested);
        if self.rule.step(now_ms, wanted, used, pushed) {
            CEILING.store(self.rule.now, Relaxed);
            NEWS.store(true, Relaxed);
        }
        if self.rule.tight != self.said_tight {
            self.said_tight = self.rule.tight;
            tracing::info!(
                tight = self.rule.tight,
                ceiling_mib = self.rule.now >> 20,
                game_mib = local.requested >> 20,
                moved_out_mib = local.moved >> 20,
                all_programs_mib = local.all >> 20,
                "memory governor"
            );
        }
        let give = self.rule.tight && now_ms >= self.next_give_back;
        if give {
            self.next_give_back = now_ms + GIVE_BACK_MS;
        }
        give
    }

    fn release(&mut self) {
        self.rule = Rule::default();
        if CEILING.swap(u64::MAX, Relaxed) != u64::MAX {
            NEWS.store(true, Relaxed);
        }
    }
}

#[cfg(test)]
#[path = "tests/governor.rs"]
mod tests;
