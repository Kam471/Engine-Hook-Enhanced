//! The memory figures of every build: one line at the start, one a minute,
//! a warning when a limit comes close, and the last figures in the removal
//! report and in every stop.
//!
//! Four things are kept apart:
//!
//! - **VRAM**: what the process has on the card against the share Windows
//!   gives it (`QueryVideoMemoryInfo`), and the system memory the card reads;
//! - **card window**: the fullest of the fixed-size windows through which the
//!   card reads system memory ([`crate::machine::card::card_windows`]);
//! - **RAM**: the working set, and the physical memory still free;
//! - **commit**: memory promised to programs, RAM plus page file. It is not
//!   the page file in use: a promise nobody touched is counted too, and so is
//!   the process's own VRAM. At the limit every new allocation fails.
//!
//! [`Watch::tick`] runs on the heap reserve thread once a second: a handful of
//! system calls, no title thread, nothing per draw or bind. The figures stay
//! in atomics; [`report`] reads them on a stop's thread and asks the system
//! only for what needs neither the device nor a lock of ours. The card's clocks
//! and tuning come with them, from a reader of their own
//! ([`crate::machine::card::card_clocks`], [`crate::machine::card::card_tuning`]).

use std::borrow::Cow;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock, Weak};

use enginehook_core::budget::{GAUGE, LiveMark, content_fit};
use enginehook_core::title_loads::{Ask, REFUSED};
use windows::Win32::Foundation::LUID;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessHandleCount};

use crate::resource::alloc::Allocator;
use crate::resource::alloc::streamed::STREAMED;
use crate::machine::card::{card_clocks, card_tuning};
use crate::machine::card::card_windows::{self, Card, Window, CLASSES};
use super::cold_targets;
use super::held;
use super::memory_line::gib;
use super::os_memory::{self, Reading};
use super::ray_tracing_memory;
use super::shared_ledger::Ledger;
use crate::present::late;
use crate::residency::{Budget, VideoMemory};

/// How often the figures are read.
const READ_MS: u64 = 1_000;
/// How often the line is written.
pub const LINE_MS: u64 = 60_000;
/// How often the streamed pools are read for the room in their holes.
const HOLES_MS: u64 = 200;
/// A cause is not named again sooner than this, however often it returns.
const AGAIN_MS: u64 = 120_000;
/// So many readings in a row (one a second) over the Windows video-memory
/// budget, and the empty blocks of the pools for GPU-written memory are given
/// back, as a frame reset does (for example another upscaler). A card that is
/// merely full keeps them: the next frames make them anew, and that costs a hitch.
const GROOM_AFTER: u32 = 10;
/// Not again sooner than this.
const GROOM_RETRY_MS: u64 = 120_000;
/// On a small card sooner, with a look at the targets nobody uses
/// ([`cold_targets`]).
const SMALL_RETRY_MS: u64 = 10_000;
/// From this percent of the Windows budget its pools' spare blocks go too.
const HARDLY_ANY: u64 = 96;

const GIB: u64 = 1 << 30;
/// Less commit left than this is close to the limit: the largest load burst
/// measured takes 3.6 GiB above what the process holds afterwards.
pub(crate) const COMMIT_LOW: u64 = 4 * GIB;
/// Less free RAM than this: Windows takes pages from running programs. Runs
/// with 1.2 GiB free played without a fault.
pub(crate) const RAM_LOW: u64 = GIB;
/// System memory the card reads: 2.0 to 2.7 GiB in every measured run. Past
/// this Windows has moved card memory out.
pub(crate) const SHARED_HIGH: u64 = 4 * GIB;
/// Card memory moved out from which the log says so: the smallest heap block of
/// ours, so at least one whole block is out.
const MOVED_TOLD: u64 = 8 << 20;

/// What the system says about RAM, commit and this process.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct System {
    pub ram: u64,
    pub ram_free: u64,
    pub commit_limit: u64,
    pub commit_left: u64,
    pub working_set: u64,
    pub private: u64,
    pub handles: u32,
}

/// Reads [`System`]; a figure the system refuses stays 0. No device and no
/// lock of ours.
pub fn system() -> System {
    let mut out = System::default();
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: a live structure of the length it states.
    if unsafe { GlobalMemoryStatusEx(&mut status) }.is_ok() {
        (out.ram, out.ram_free) = (status.ullTotalPhys, status.ullAvailPhys);
        (out.commit_limit, out.commit_left) = (status.ullTotalPageFile, status.ullAvailPageFile);
    }
    if let Some((private, working_set)) = process_memory() {
        (out.private, out.working_set) = (private, working_set);
    }
    // SAFETY: the pseudo handle of this process and a live out value.
    let _ = unsafe { GetProcessHandleCount(GetCurrentProcess(), &mut out.handles) };
    out
}

/// The process's private commit and working set, when the system answers.
pub(crate) fn process_memory() -> Option<(u64, u64)> {
    let mut counters =
        PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    // SAFETY: the pseudo handle of this process; `counters` is a live
    // PROCESS_MEMORY_COUNTERS_EX of the size passed.
    unsafe {
        GetProcessMemoryInfo(
            GetCurrentProcess(),
            (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(),
            counters.cb,
        )
    }
    .ok()?;
    Some((counters.PrivateUsage as u64, counters.WorkingSetSize as u64))
}

/// The last video memory reading, for a stop: budget, usage, shared usage,
/// and when it was read (0: never).
static LAST: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

fn keep(video: &VideoMemory, now_ms: u64) {
    LAST[0].store(video.local.budget, Ordering::Relaxed);
    LAST[1].store(video.local.usage, Ordering::Relaxed);
    LAST[2].store(video.shared.usage, Ordering::Relaxed);
    LAST[3].store(now_ms.max(1), Ordering::Relaxed);
}

/// Whether the game held more of the card than Windows gives it, as last read.
#[inline]
pub fn over_budget() -> bool {
    LAST[1].load(Ordering::Relaxed) > LAST[0].load(Ordering::Relaxed)
}

/// The readings in a row over the budget, this one counted.
fn readings_over(before: u32, usage: u64, budget: u64) -> u32 {
    if budget != 0 && usage > budget { before.saturating_add(1) } else { 0 }
}

/// What the game held of the card's own memory and what Windows gives it,
/// bytes, as last read (a second old at most in play; 0: never read).
#[inline]
pub(crate) fn video_last() -> (u64, u64) {
    (LAST[1].load(Ordering::Relaxed), LAST[0].load(Ordering::Relaxed))
}

/// What the graphics kernel said last of the card's own memory: what of the game
/// Windows moved out of it, what all programs hold in it and what nobody holds
/// (`MAX`: not told).
static KERNEL: [AtomicU64; 3] = [const { AtomicU64::new(u64::MAX) }; 3];
/// The first of them by the kernel's five priority classes.
static MOVED: [AtomicU64; 5] = [const { AtomicU64::new(u64::MAX) }; 5];

fn keep_kernel(card: Option<&Card>) {
    KERNEL[0].store(card.and_then(Card::moved_all).unwrap_or(u64::MAX), Ordering::Relaxed);
    let classes = card.and_then(|c| c.moved).unwrap_or([u64::MAX; 5]);
    MOVED.iter().zip(classes).for_each(|(kept, bytes)| kept.store(bytes, Ordering::Relaxed));
    KERNEL[1].store(card.map_or(u64::MAX, |c| c.all), Ordering::Relaxed);
    KERNEL[2].store(card.map_or(u64::MAX, Card::free), Ordering::Relaxed);
}

/// The card's rows of `memory.tsv`, as last read; `None`: not told.
pub fn card_rows() -> [(&'static str, Option<u64>); 9] {
    let told = |kept: &AtomicU64| Some(kept.load(Ordering::Relaxed)).filter(|bytes| *bytes != u64::MAX);
    let (kernel, moved) = (|at: usize| told(&KERNEL[at]), |class: usize| told(&MOVED[class]));
    let (usage, budget) = video_last();
    let left = Some(budget.saturating_sub(usage)).filter(|_| budget != 0);
    [
        ("moved-out", kernel(0)),
        ("moved-out-minimum", moved(0)),
        ("moved-out-low", moved(1)),
        ("moved-out-normal", moved(2)),
        ("moved-out-high", moved(3)),
        ("moved-out-maximum", moved(4)),
        ("all-programs", kernel(1)),
        ("free", kernel(2)),
        ("budget-left", left),
    ]
}

/// The adapter, and its count of resets when the game started.
static ADAPTER: OnceLock<(LUID, u32)> = OnceLock::new();
/// The fullest window as last read (number, size, taken, ours) and the most
/// that was ever taken in it.
static WINDOW: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

fn keep_window(w: &Window) {
    if WINDOW[0].swap(u64::from(w.id), Ordering::Relaxed) != u64::from(w.id) {
        WINDOW[4].store(0, Ordering::Relaxed);
    }
    for (at, value) in WINDOW[1..4].iter().zip([w.limit, w.committed, w.own]) {
        at.store(value, Ordering::Relaxed);
    }
    WINDOW[4].fetch_max(w.committed, Ordering::Relaxed);
}

/// The kept window for a line; nothing before the first reading.
fn window_text(out: &mut String, [id, limit, taken, own, most]: [u64; 5]) {
    if limit != 0 {
        let _ = write!(
            out,
            "; card window #{id} {:.2} of {:.2} GiB (game {:.2}, most {:.2})",
            gib(taken),
            gib(limit),
            gib(own),
            gib(most)
        );
    }
}

fn window_now() -> [u64; 5] {
    [0, 1, 2, 3, 4].map(|i: usize| WINDOW[i].load(Ordering::Relaxed))
}

/// The card's windows and resets as the graphics kernel counts them at this
/// moment, for the removal report.
#[cold]
pub(crate) fn card_now() -> Option<String> {
    let (adapter, resets) = ADAPTER.get()?;
    card_windows::read(*adapter).map(|card| card_windows::text(&card, Some(*resets)))
}

/// The figures for a removal report or a stop: video memory as last read (the
/// device is not asked), RAM and commit as they are now.
#[cold]
pub fn report() -> String {
    let [budget, usage, shared, at] = [0, 1, 2, 3].map(|i: usize| LAST[i].load(Ordering::Relaxed));
    let age = (at != 0).then(|| enginehook_contract::progress::now_ms().saturating_sub(at));
    let mut out = report_text(budget, usage, shared, age, &system());
    window_text(&mut out, window_now());
    super::shared_ledger::report(&mut out);
    let _ = write!(out, "; {}; {}; {}", ray_tracing_memory::report(), card_clocks::report(), card_tuning::report());
    if let Some(counted) = counted_text() {
        let _ = write!(out, "; {counted}");
    }
    out
}

fn report_text(budget: u64, usage: u64, shared: u64, age_ms: Option<u64>, system: &System) -> String {
    let mut out = String::from("memory: ");
    match age_ms {
        Some(age) => {
            let _ = write!(
                out,
                "VRAM {:.1} of {:.1} GiB, shared {:.1} (read {age} ms ago); ",
                gib(usage),
                gib(budget),
                gib(shared)
            );
        }
        None => out.push_str("VRAM not read yet; "),
    }
    host(&mut out, system);
    out
}

/// RAM and commit, as every line words them.
fn host(out: &mut String, s: &System) {
    let _ = write!(
        out,
        "RAM process {:.1}, free {:.1} of {:.1} GiB; commit process {:.1}, left {:.1} of {:.1} GiB",
        gib(s.working_set),
        gib(s.ram_free),
        gib(s.ram),
        gib(s.private),
        gib(s.commit_left),
        gib(s.commit_limit)
    );
}

/// What the title is told of the card: its limit, what it holds, and the
/// free bytes inside the texture heaps that figure is read with.
#[derive(Clone, Copy, Debug)]
struct Told {
    limit: u64,
    used: u64,
    free: u64,
}

fn told() -> Told {
    Told { limit: GAUGE.budget(), used: GAUGE.title_used(), free: GAUGE.spare() }
}

/// The card's figures with what the title was told it may fill.
fn card(out: &mut String, v: &VideoMemory, title: Told) {
    let _ = write!(
        out,
        "VRAM {:.1} of {:.1} GiB (title's limit {:.1}, room {:.2}, free in texture blocks {:.2}), shared {:.1}; ",
        gib(v.local.usage),
        gib(v.local.budget),
        gib(title.limit),
        gib(title.limit.saturating_sub(title.used)),
        gib(title.free),
        gib(v.shared.usage)
    );
}

/// Writes the start line.
pub(crate) fn started(budget: &Budget) {
    let mut line = String::from("memory at the start: ");
    if let Ok(video) = budget.read() {
        keep(&video, enginehook_contract::progress::now_ms());
        card(&mut line, &video, told());
    }
    host(&mut line, &system());
    enginehook_contract::elog!(perf, info, "{line}");
    if let Some((adapter, card)) = budget.luid().and_then(|adapter| Some((adapter, card_windows::read(adapter)?))) {
        let _ = ADAPTER.set((adapter, card.resets));
        enginehook_contract::elog!(perf, info, "{}", card_windows::text(&card, None));
    }
    card_clocks::started(budget);
    crate::measure::gpu_load::watch_others(budget.luid());
}

/// What a warning names, in the order it names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cause {
    Card,
    Given,
    Shared,
    Commit,
    Ram,
    Window,
}

const CAUSES: [Cause; 6] = [Cause::Card, Cause::Given, Cause::Shared, Cause::Commit, Cause::Ram, Cause::Window];

impl Cause {
    fn holds(self, video: &VideoMemory, s: &System, window: Option<&Window>) -> bool {
        match self {
            Cause::Card => video.local.budget != 0 && video.local.usage > video.local.budget,
            Cause::Given => GAUGE.engine_budget(video.local.budget) == 0,
            Cause::Shared => video.shared.usage > SHARED_HIGH,
            Cause::Commit => s.commit_limit != 0 && s.commit_left < COMMIT_LOW,
            Cause::Ram => s.ram != 0 && s.ram_free < RAM_LOW,
            Cause::Window => window.is_some_and(Window::nearly_full),
        }
    }

    fn text(self, video: &VideoMemory, s: &System) -> Cow<'static, str> {
        Cow::Borrowed(match self {
            Cause::Card => "the game uses more card memory than Windows gives it, so Windows moves part of it to slower system memory",
            Cause::Given => "Windows gives the game almost no card memory now, as when another program is in front or needs it, so the game loads no textures until it gets some back",
            Cause::Shared => "the card reads much of its data from system memory, which is slower",
            Cause::Commit => return Cow::Owned(commit_text(video.local.usage + video.shared.usage, s)),
            Cause::Ram => "almost no RAM is free, so Windows takes memory from running programs",
            Cause::Window => "a window through which the card reads system memory is almost full; other projects saw RX 6000 cards lose the device when it fills",
        })
    }
}

/// The line on card memory Windows moved out; none below [`MOVED_TOLD`].
fn moved_text(card: &Card, video: &VideoMemory) -> Option<String> {
    let moved = card.moved_all().filter(|bytes| *bytes >= MOVED_TOLD)?;
    let classes: Vec<String> = card.moved?.iter().zip(CLASSES).filter(|(bytes, _)| **bytes != 0).map(|(bytes, name)| format!("{name} {}", bytes >> 20)).collect();
    Some(format!(
        "Windows moved {} MiB of the game's card memory out to slower system memory (by priority: {}; game {:.1} of {:.1} GiB, all programs {:.1}, free {:.1}); told once",
        moved >> 20,
        classes.join(", "),
        gib(video.local.usage),
        gib(video.local.budget),
        gib(card.all),
        gib(card.free())
    ))
}

/// Who holds the commit and what the player can do. `card` is what the game
/// has on the card and shares with it: Windows counts that as commit too.
fn commit_text(card: u64, s: &System) -> String {
    let used = s.commit_limit.saturating_sub(s.commit_left);
    format!(
        "Windows has promised programs {:.1} of the {:.1} GiB it can (RAM {:.1} + page file {:.1}), and at the limit programs, this one too, \
         can close without a message. The game holds {:.1}, about {:.1} of it for the graphics card; Windows and other programs hold {:.1}. \
         What helps: close other programs (browser, recorder, launchers), keep room free on the disk with the page file, \
         and let Windows manage its size or set a larger one",
        gib(used),
        gib(s.commit_limit),
        gib(s.ram),
        gib(s.commit_limit.saturating_sub(s.ram)),
        gib(s.private),
        gib(card.min(s.private)),
        gib(used.saturating_sub(s.private)),
    )
}

/// Which causes are named now: those that hold, did not hold at the last
/// reading and were not named in the last [`AGAIN_MS`].
#[derive(Default)]
struct Warned {
    held: [bool; CAUSES.len()],
    again: [u64; CAUSES.len()],
}

impl Warned {
    fn news(&mut self, now_ms: u64, holds: [bool; CAUSES.len()]) -> Vec<Cause> {
        let mut out = Vec::new();
        for (i, cause) in CAUSES.into_iter().enumerate() {
            if holds[i] && !self.held[i] {
                if now_ms < self.again[i] {
                    // Still news once the pause is over.
                    continue;
                }
                self.again[i] = now_ms + AGAIN_MS;
                out.push(cause);
            }
            self.held[i] = holds[i];
        }
        out
    }
}

/// What the disk and the title's loading did over one line's interval.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Flow {
    seconds: f64,
    read: u64,
    paged_in: u64,
    paged_out: u64,
    /// Requests the title waits for at this moment.
    waiting: u64,
    /// Share of the readings in which the title had no room on the card.
    held_percent: u64,
    /// Times the title found no room for a texture, by [`Ask`].
    refused: [u64; Ask::ALL.len()],
}

fn flow(before: &Reading, now: &Reading, ms: u64) -> Flow {
    let pages = |new: u32, old: u32| u64::from(new.wrapping_sub(old)) * os_memory::PAGE;
    Flow {
        seconds: ms as f64 / 1e3,
        read: now.process_read.saturating_sub(before.process_read),
        paged_in: pages(now.page_in, before.page_in),
        paged_out: pages(now.page_out, before.page_out),
        ..Flow::default()
    }
}

fn line(video: &VideoMemory, title: Told, s: &System, flow: Option<&Flow>, window: [u64; 5]) -> String {
    let mut out = String::from("memory: ");
    card(&mut out, video, title);
    host(&mut out, s);
    if let Some(f) = flow {
        let rate = |bytes: u64| bytes as f64 / f.seconds.max(1e-3) / (1u64 << 20) as f64;
        let _ = write!(
            out,
            "; last {:.0} s: game read {:.1} MiB/s, PC paged in {:.1} out {:.1} MiB/s, loads waiting {}, title without room {}%",
            f.seconds,
            rate(f.read),
            rate(f.paged_in),
            rate(f.paged_out),
            f.waiting,
            f.held_percent
        );
        refused_text(&mut out, f.refused);
    }
    let _ = write!(out, "; handles {}", s.handles);
    window_text(&mut out, window);
    super::governor::text(&mut out);
    out
}

/// Which textures found no room, and how often: one that waits counts once a
/// frame. Nothing when all found it.
fn refused_text(out: &mut String, refused: [u64; Ask::ALL.len()]) {
    let mut before = ", no room for";
    for (ask, times) in Ask::ALL.into_iter().zip(refused).filter(|&(_, times)| times != 0) {
        let _ = write!(out, "{before} {} {times}x", ask.name());
        before = ",";
    }
}

/// The main holders of RAM the crates above book themselves, and their bytes.
type Holders = fn() -> Vec<(&'static str, usize)>;
static HOLDERS: OnceLock<Holders> = OnceLock::new();

/// Names who tells the holders for the minute's line; the first caller stays.
pub fn name_holders(holders: Holders) {
    let _ = HOLDERS.set(holders);
}

/// How full what the title keeps to a fixed size is, for the same line.
type Room = fn() -> Option<String>;
static ROOM: OnceLock<Room> = OnceLock::new();

/// Names who tells it; the first caller stays.
pub fn name_room(room: Room) {
    let _ = ROOM.set(room);
}

/// Counts of the title's own that the crates above read: once a second, and as
/// text (`None`: nothing to say yet).
static COUNTED: OnceLock<(fn(), fn() -> Option<String>)> = OnceLock::new();

/// Names who reads such counts and who words them for the minute's line and a
/// stop; the first caller stays.
pub fn name_counted(read: fn(), text: fn() -> Option<String>) {
    let _ = COUNTED.set((read, text));
}

fn counted_text() -> Option<String> {
    COUNTED.get().and_then(|(_, text)| text())
}

/// The holders as committed, largest first, and the driver's pipelines: they
/// are the largest holder without a figure of its own.
fn holders_text(mut held: Vec<(&'static str, usize)>, pipelines: u64) -> String {
    held.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
    let mut out = String::from("RAM by name, MiB committed:");
    for (name, bytes) in held {
        let _ = write!(out, " {name} {},", bytes >> 20);
    }
    let _ = write!(out, " and in the driver {pipelines} pipelines");
    out
}

/// What the card writes, by shape: a walk of the book, which the crates above have.
type Written = fn() -> Option<String>;
static WRITTEN: OnceLock<Written> = OnceLock::new();
/// The first of the minute's lines has it, and every one this many after.
const WRITTEN_EVERY: u64 = 5;

/// Names who tells what the card writes for the minute's lines; the first caller stays.
pub fn name_written(written: Written) {
    let _ = WRITTEN.set(written);
}

/// The reader's state, on the heap reserve thread.
pub(crate) struct Watch {
    budget: Budget,
    allocator: Weak<Allocator>,
    next_read: u64,
    next_line: u64,
    /// The disk totals at the last line and when they were read.
    before: Option<(Reading, u64)>,
    readings: u64,
    without_room: u64,
    /// The title's refusals at the last line.
    refused: [u64; Ask::ALL.len()],
    warned: Warned,
    ledger: Ledger,
    late: late::Reader,
    /// The log said that Windows moved card memory out.
    moved_told: bool,
    /// How long the game is over its budget, and when its empty GPU-written
    /// blocks may be asked back again.
    over: u32,
    next_groom: u64,
    /// The same for a small card.
    next_small: u64,
    governor: Option<super::governor::Governor>,
    /// The most streamed content the title held while the budget had room, for
    /// the room it has to load back what it evicted, and when that is read next.
    holes: LiveMark,
    next_holes: u64,
    /// The streamed content in use at the last reading, for the minute's line,
    /// and what fits of it beside the rest of the card.
    live: u64,
    fit: u64,
    /// The minute's lines written so far.
    lines: u64,
}

/// Whether the game has `percent` of what Windows gives it, or more.
fn filled(video: &VideoMemory, percent: u64) -> bool {
    video.local.budget != 0 && video.local.usage.saturating_mul(100) >= video.local.budget.saturating_mul(percent)
}

impl Watch {
    pub(crate) fn new(device: &windows::Win32::Graphics::Direct3D12::ID3D12Device, budget: Budget, allocator: &Arc<Allocator>) -> Self {
        let now = enginehook_contract::progress::now_ms();
        Self {
            governor: super::governor::Governor::new(device, budget.card_bytes()),
            budget,
            allocator: Arc::downgrade(allocator),
            next_read: 0,
            next_line: now + LINE_MS,
            before: os_memory::read().map(|r| (r, now)),
            readings: 0,
            without_room: 0,
            refused: REFUSED.read(),
            warned: Warned::default(),
            ledger: Ledger::default(),
            late: late::Reader::new(),
            over: 0,
            next_groom: 0,
            next_small: 0,
            holes: LiveMark::new(),
            next_holes: 0,
            live: 0,
            fit: u64::MAX,
            lines: 0,
            moved_told: false,
        }
    }

    /// One round of the reserve thread: one clock read unless a second passed,
    /// or the governor's fifth of one.
    pub(crate) fn tick(&mut self) {
        let now = enginehook_contract::progress::now_ms();
        cold_targets::tick(now);
        if let Some(governor) = &mut self.governor {
            let budget = &self.budget;
            let local = || budget.read_local().ok().map(|l| (l.budget, l.usage));
            if governor.tick(now, local) && let Some(allocator) = self.allocator.upgrade() {
                allocator.give_back_written();
            }
        }
        if now >= self.next_holes && let Some(allocator) = self.allocator.upgrade() {
            // What the title evicted is a hole in a heap, not a heap less: with
            // nothing left under the budget it still loads it back into the holes.
            // Read more often than the rest: a load into a hole shows nowhere else.
            self.next_holes = now + HOLES_MS;
            let holes = allocator.streamed_holes();
            let heaps: u64 = STREAMED.iter().map(|&category| held::bytes(category)).sum();
            self.live = heaps.saturating_sub(holes.free);
            // Against what Windows gives, not the governor's ceiling: that one
            // falls with every byte Windows moves out, and the title's content
            // with it. Before the first reading nothing is known of the budget.
            self.fit = match LAST[0].load(Ordering::Relaxed) {
                0 => u64::MAX,
                budget => content_fit(budget, GAUGE.used(), heaps),
            };
            GAUGE.publish_holes(self.holes.read(GAUGE.left(), holes.usable, self.live, self.fit));
        }
        if now < self.next_read {
            return;
        }
        self.next_read = now + READ_MS;
        if let Some((read, _)) = COUNTED.get() {
            read();
        }
        let allocator = self.allocator.upgrade();
        if let Some(allocator) = &allocator {
            let (free, held) = allocator.texture_block_bytes();
            GAUGE.publish_spare(free, held);
            ray_tracing_memory::read(allocator);
        }
        // The adapter answers, not the device: a refusal leaves the last
        // figures in place.
        let Ok(video) = self.budget.read() else { return };
        keep(&video, now);
        self.over = readings_over(self.over, video.local.usage, video.local.budget);
        if self.over >= GROOM_AFTER && now >= self.next_groom {
            self.next_groom = now + GROOM_RETRY_MS;
            if let Some(allocator) = &allocator {
                allocator.give_back_written();
                enginehook_contract::elog!(
                    perf,
                    info,
                    "video memory over the Windows budget ({:.2} of {:.2} GiB): returning empty GPU-written heap blocks",
                    gib(video.local.usage),
                    gib(video.local.budget)
                );
            }
        }
        if now >= self.next_small && GAUGE.small_card() {
            self.next_small = now + SMALL_RETRY_MS;
            // Not before there is hardly anything left: a pool in use makes its
            // spare block again, which takes time too.
            if filled(&video, HARDLY_ANY)
                && let Some(allocator) = &allocator
            {
                allocator.give_back_empty();
            }
            let round = super::target_use::lower_cold();
            if round.gone != 0 {
                enginehook_contract::elog!(
                    perf,
                    info,
                    "cold targets: {} more go first when the card is full, {} MiB; {} MiB in all",
                    round.gone,
                    round.bytes >> 20,
                    cold_targets::away_bytes() >> 20
                );
            }
            GAUGE.publish_first_out(cold_targets::away_bytes());
        }
        let title = told();
        self.readings += 1;
        self.without_room += u64::from(title.used >= title.limit);
        let system = system();
        super::short::read(&system);
        self.late.read(now, late::Room { vram: video.local.usage, budget: video.local.budget, commit_left: system.commit_left });
        let card = ADAPTER.get().and_then(|(adapter, _)| card_windows::read(*adapter));
        keep_kernel(card.as_ref());
        if !self.moved_told
            && let Some(text) = card.as_ref().and_then(|card| moved_text(card, &video))
        {
            self.moved_told = true;
            enginehook_contract::elog!(perf, warn, "{text}");
        }
        let windows = || card.as_ref().map_or_else(String::new, card_windows::places);
        self.ledger.read(now, &video, allocator.as_deref(), windows);
        let window = card.as_ref().and_then(Card::fullest);
        if let Some(window) = &window {
            keep_window(window);
        }
        let (fill, evicted) = window.map_or((0, 0), |w| (w.committed, w.evicted));
        let card_evicted = card.as_ref().map_or(0, |c| c.card_evicted);
        super::last_seconds::keep(&[
            fill,
            evicted,
            video.shared.usage,
            video.local.usage,
            video.local.budget,
            card_evicted,
            system.commit_left,
            system.working_set,
        ]);
        let news = self.warned.news(now, CAUSES.map(|cause| cause.holds(&video, &system, window.as_ref())));
        if !news.is_empty() {
            let why = news.into_iter().map(|cause| cause.text(&video, &system)).collect::<Vec<_>>().join("; ");
            enginehook_contract::elog!(perf, warn, "memory is short: {why}. {}", line(&video, title, &system, None, window_now()));
        }
        if now >= self.next_line {
            self.next_line = now + LINE_MS;
            let disk = os_memory::read();
            let refused = REFUSED.read();
            let flow = self.before.zip(disk).map(|((before, at), disk)| Flow {
                waiting: enginehook_contract::pending::count_of("dstorage"),
                held_percent: self.without_room * 100 / self.readings.max(1),
                refused: std::array::from_fn(|i| refused[i].wrapping_sub(self.refused[i])),
                ..flow(&before, &disk, now - at)
            });
            enginehook_contract::elog!(perf, info, "{}", line(&video, title, &system, flow.as_ref(), window_now()));
            enginehook_contract::elog!(perf, info, "{}", card_clocks::minute());
            if let Some(allocator) = &allocator {
                enginehook_contract::elog!(perf, info, "{}", super::by_kind::line(allocator, video.local.usage, super::by_kind::Streamed { live: self.live, mark: self.holes.mark(), most: self.holes.most(self.fit), room: GAUGE.holes() }));
            }
            if self.lines.is_multiple_of(WRITTEN_EVERY) && let Some(written) = WRITTEN.get().and_then(|written| written()) {
                enginehook_contract::elog!(perf, info, "{written}");
            }
            self.lines += 1;
            enginehook_contract::elog!(perf, info, "{}", ray_tracing_memory::line());
            if let Some(sizes) = ray_tracing_memory::sizes_line() {
                enginehook_contract::elog!(perf, info, "{sizes}");
            }
            if let Some(late) = self.late.line(now, LINE_MS) {
                enginehook_contract::elog!(perf, info, "{late}");
            }
            if let Some(pictures) = crate::streamline::dlss::line() {
                enginehook_contract::elog!(perf, info, "{pictures}");
            }
            if let Some(held) = crate::streamline::holds::line() {
                enginehook_contract::elog!(perf, info, "{held}");
            }
            if let Some(holders) = HOLDERS.get() {
                enginehook_contract::elog!(perf, info, "{}", holders_text(holders(), super::shared_ledger::pipelines()));
            }
            if let Some(room) = ROOM.get().and_then(|room| room()) {
                enginehook_contract::elog!(perf, info, "{room}");
            }
            if cold_targets::on() {
                enginehook_contract::elog!(perf, info, "{}", super::target_use::cold_line());
            }
            if let Some(counted) = counted_text() {
                enginehook_contract::elog!(perf, info, "{counted}");
            }
            self.before = disk.map(|disk| (disk, now));
            (self.readings, self.without_room, self.refused) = (0, 0, refused);
        }
    }
}

#[cfg(test)]
#[path = "tests/memory_watch.rs"]
mod tests;
