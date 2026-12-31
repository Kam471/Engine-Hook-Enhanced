//! The GPU memory gauge: the two numbers the engine's streaming admission
//! asks for (how many bytes it may keep resident, how many it holds now).
//!
//! Both numbers describe the whole process in local video memory, as the OS
//! counts it (`IDXGIAdapter3::QueryVideoMemoryInfo(LOCAL)`):
//!
//! - `budget` is the OS `Budget` less [`margin`]: the room the engine may fill
//!   while the process stays under the OS share.
//! - `used` is the OS `CurrentUsage` (every heap, committed resource,
//!   swap chain, PSO and driver allocation of the process). Between two OS
//!   queries it moves by the allocator's own heap growth since the last
//!   query ([`estimate_used`]), the estimate D3D12MA's `GetBudget` makes, so
//!   no allocation asks the OS.
//!
//! The title is told `used` less the room its next textures find in heaps the
//! process already holds ([`Gauge::title_used`]).
//!
//! The backend publishes them once per frame; the engine's getters read them
//! with one relaxed load each: no API call and no lock on the query path. A
//! value of 0 means "not published yet"; the reader decides whether that is
//! a refusal.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use enginehook_telemetry::ab_on;

/// One process-wide gauge.
pub struct Gauge {
    budget: AtomicU64,
    used: AtomicU64,
    /// The OS `Budget` at the last query, margin included.
    os_budget: AtomicU64,
    /// The monotonic millisecond from which the OS budget is asked again.
    next_query_ms: AtomicU64,
    /// The OS `CurrentUsage` at the last query.
    usage_at_query: AtomicU64,
    /// The allocator's local heap bytes at the last query.
    heap_at_query: AtomicU64,
    /// Free bytes inside the sampled-texture heaps ([`Gauge::title_used`]).
    spare: AtomicU64,
    /// [`Gauge::used`] when they were read.
    used_at_spare: AtomicU64,
    /// Bytes of the sampled-texture heaps when they were read, less the fewest
    /// they were since the process came to the OS budget; 0 under it.
    grown_past: AtomicU64,
    /// [`Gauge::grown_past`]'s fewest bytes; 0 under the OS budget.
    held_least: AtomicU64,
    /// Bytes held of what the title let go of ([`keep_rooms`]).
    kept: AtomicU64,
    /// The card is a small one ([`Room::SMALL`]).
    small: AtomicBool,
    /// What Windows itself gives, when a governor holds `os_budget` under it
    /// ([`Gauge::publish_windows_budget`]); 0: not told.
    windows: AtomicU64,
    /// The room for loads into holes ([`hole_room`]).
    holes: AtomicU64,
    /// [`Gauge::used`] when it was read.
    used_at_holes: AtomicU64,
    /// Somebody reads it: what the title may load into holes goes by what fits
    /// beside the rest, and not by [`share_room`], which knows nothing of that.
    holes_read: AtomicBool,
    /// Bytes marked to leave the card first ([`Gauge::publish_first_out`]).
    first_out: AtomicU64,
    /// Nothing the title let go of is to be held ([`Gauge::keep_nothing`]).
    none_kept: AtomicBool,
}

/// How often the OS is asked again without news of the budget
/// ([`Gauge::budget_due`]). A changed budget is asked for in the frame that
/// hears of it; this look is for the process's own usage, of which no news
/// comes: its growth between two queries is tracked by the allocator
/// ([`estimate_used`]), what grows outside it (pipelines, driver) by nobody. One
/// `QueryVideoMemoryInfo` is a kernel thunk of a few microseconds: once a second
/// costs nothing measurable.
pub const BUDGET_QUERY_INTERVAL_MS: u64 = 1_000;

/// The smallest share of the OS budget kept free of engine content.
pub const MARGIN_MIN: u64 = 1536 << 20;

/// The most free heap room the title is told of ([`Gauge::title_used`]); less
/// beside much kept content ([`spare_beside`]).
pub const SPARE_MOST: u64 = MARGIN_MIN / 2;

/// Percent of the Windows budget from which a small card is
/// [`Gauge::critical`].
pub const CRITICAL: u64 = 90;

/// What stays free under the OS budget when the title is over its limit and
/// loads into free heap room ([`reuse_room`]): two 64 MiB texture blocks, one
/// for a texture that fits no hole and one for a heap of another kind made
/// in the same moment, and 384 MiB for what grows afterwards without the
/// title holding a byte more.
///
/// Two play logs of a 10 GiB card. With the two blocks alone the title's heaps
/// grew by 490 MiB in the minute after a change of scene and the process ended
/// 100 MiB over Windows' budget. With 256 MiB the card filled at 8.5 of
/// 8.7 GiB and stood at 9.1 half an hour later, with 450 to 650 MiB moved out
/// by Windows: the heaps of the same streamed content had grown by 480 MiB, as
/// the holes in them stopped fitting what was loaded, and the driver's memory
/// by 210 MiB with the pipelines made in play. Content that is never loaded
/// takes no heap that can break up. Past this the title still loads back what
/// it held into the holes it leaves ([`hole_room`]).
pub const REUSE_KEEP: u64 = 512 << 20;

/// The room the title keeps past its limit, from the free bytes in the
/// texture heaps and what the process holds: half of the smaller of the free
/// room and what is left under the OS budget past [`REUSE_KEEP`].
///
/// The limit holds back content, but memory outside the title's check
/// (geometry, ray tracing, pipelines, a budget Windows lowers) can carry the
/// process past it. A texture evicted then gives back room inside a heap,
/// not a heap, so a figure of the process's memory alone would leave the
/// title without room however much it evicts. Half, because not every load
/// finds a hole of its size: what does not fit makes a new heap, that heap is
/// counted at once, and the next answer is smaller.
pub const fn reuse_room(os_budget: u64, used: u64, spare: u64) -> u64 {
    let left = os_budget.saturating_sub(used).saturating_sub(REUSE_KEEP);
    (if spare < left { spare } else { left }) / 2
}

/// The most the title is told of room for loads into holes ([`hole_room`]):
/// a texture block's worth, which holds the largest streamed texture with its
/// chain (4096 x 4096 at 8 bits a texel, 22 MiB) and a streamed resource of
/// several textures beside it. The title asks every frame, so this bounds no
/// rate of loading; it bounds what one admission may be.
pub const HOLE_ROOM: u64 = 64 << 20;

/// The room the title keeps for loading back what it evicted, whatever is
/// left under the OS budget: half of `usable`, the bytes of the largest hole
/// of each block of the streamed pools, at most [`HOLE_ROOM`], and never past
/// `mark`, the most streamed content (`live` bytes) it held while the budget
/// had room ([`LiveMark`]).
///
/// An eviction gives back a hole in a heap, not the heap. [`reuse_room`]
/// counts holes only as far as there is room under the OS budget, for the
/// load that fits none. When the process holds all of that budget, or the
/// budget was lowered under what it holds, that room is nothing: the title
/// evicts down to its coarsest content, the process holds as much as before,
/// and nothing it dropped can come back. A script that waits for content then
/// waits for ever. A load into a hole takes no byte of the card, so it needs
/// no room under the budget. Half, and only the largest hole of a block,
/// because a load needs one hole of its size.
///
/// The bound is the title's own content, not the heaps: what it holds less
/// than its mark it has evicted, and that much it may load again. A load that
/// fits no hole makes a heap, but it counts as content like any other, so the
/// heaps grow by what holes cannot take of the evicted bytes and no more. (A
/// bound on the heaps' growth ended this room for good after one block, with
/// 1.3 GiB free inside them: an eviction does not make a heap smaller.)
pub const fn hole_room(usable: u64, live: u64, mark: u64) -> u64 {
    let back = mark.saturating_sub(live);
    let half = usable / 2;
    let room = if half < HOLE_ROOM { half } else { HOLE_ROOM };
    if room < back { room } else { back }
}

/// The streamed content that fits on the card beside everything else: three
/// quarters of what the OS budget leaves the streamed heaps. `used` is all the
/// process holds, `heaps` the bytes of the streamed pools' heaps.
///
/// Three quarters, because the heaps are never full of content: in the play
/// logs of a 10 GiB card they held a quarter more than the content in them at
/// its most, and half more after a change of scene.
///
/// The rest of the card is not the title's to bound, and it moves: render
/// targets made when the world starts, ray tracing structures, and the
/// driver's memory, which rose by 160 MiB in seven minutes of play. A play log:
/// the title held 2631 MiB of streamed content while the save loaded, with
/// 5.7 GiB beside it; in play 6.3 GiB were beside it, the title loaded back to
/// 2540 MiB, and the process stood 390 MiB over the budget for as long as the
/// scene asked for that much, however many blocks were emptied meanwhile.
pub const fn content_fit(os_budget: u64, used: u64, heaps: u64) -> u64 {
    os_budget.saturating_sub(used.saturating_sub(heaps)) / 4 * 3
}

/// The most streamed content the title held while something was left under
/// the OS budget: what [`hole_room`] lets it hold again, as far as it fits
/// ([`content_fit`]). Kept by the one thread that reads the pools.
///
/// While the budget has room the title's content is its to hold, and the mark
/// rises with it. With nothing left the mark stays: the card was full with
/// that much, and the title may exchange it for other content of the same
/// size, not for more. It never falls: what the title evicted it may load
/// again when the card has the room.
#[derive(Debug, Default)]
pub struct LiveMark {
    mark: u64,
}

impl LiveMark {
    pub const fn new() -> Self {
        Self { mark: 0 }
    }

    /// One reading of the streamed pools. `left` is what is left under the OS
    /// budget ([`Gauge::left`]), `usable` the bytes of each block's largest
    /// hole together, `live` the bytes in use in the pools' heaps, `fit` what
    /// fits of them now ([`content_fit`]). Answers the room for
    /// [`Gauge::publish_holes`].
    pub fn read(&mut self, left: u64, usable: u64, live: u64, fit: u64) -> u64 {
        // The first reading too: before it nothing is known of the card.
        if (left > 0 || self.mark == 0) && live > self.mark {
            self.mark = live;
        }
        hole_room(usable, live, self.most(fit))
    }

    /// The mark, for the log.
    pub fn mark(&self) -> u64 {
        self.mark
    }

    /// What the title may load back to when `fit` is what fits: the mark, less
    /// where less fits, and never under half of it. Half stays whatever the
    /// card holds: a title told of no room at all evicts down to its coarsest
    /// content and a script that waits for content waits for ever, which is
    /// worse than memory Windows moves out.
    pub fn most(&self, fit: u64) -> u64 {
        let least = self.mark / 2;
        if fit > self.mark {
            self.mark
        } else if fit < least {
            least
        } else {
            fit
        }
    }
}

/// The part of the free room in the texture heaps that the title is told of in
/// one frame when nothing is left under the OS budget ([`share_room`]). The room
/// is read once a second, so this is also how much of it 120 frames can ask for
/// between two readings: half.
const HOLE_SHARE: u64 = 256;

/// The bytes of texture heaps that loads without a hole of their size may add
/// past the OS budget: two 64 MiB blocks. Then the title loads into holes no
/// more until heaps went back.
pub const PAST_GROWTH: u64 = 128 << 20;

/// The room of one frame in the holes of the texture heaps, whatever the OS
/// budget says: the memory is held already, and a texture placed there takes
/// nothing from the card. Without it a card that other memory filled up to the
/// OS budget loads no texture although hundreds of MiB lie free in its heaps.
///
/// `grown_past`: what the texture heaps grew since the process came to the OS
/// budget, that is what the loads told here took beside the holes.
const fn share_room(spare: u64, grown_past: u64) -> u64 {
    if grown_past >= PAST_GROWTH { 0 } else { spare / HOLE_SHARE }
}

/// The most bytes of what the title let go of that stay on any card
/// ([`keep_rooms`]). Replay of a recorded city flight: the first GiB saves
/// 58 MiB/s of reads, 2.5 GiB more only 32, and their blocks keep twice the
/// free room.
///
/// It is also a safety limit: the title is told this room is free, and before
/// any of it comes back a burst of loads may take it all. It must stay under
/// [`MARGIN_MIN`]: a larger one needs a larger margin first.
pub const KEEP_MOST: u64 = 1152 << 20;

/// The largest dropped entry that counts as small content, in bytes on the
/// card. Below it an entry costs a read of its own and holds almost nothing.
pub const SMALL_MOST: u64 = 64 << 10;

/// The room small content keeps when the title is at its limit
/// ([`small_floor`]). Beside [`REUSE_KEEP`] the margin has no room for more.
pub const SMALL_LEAST: u64 = 160 << 20;

/// The most bytes of shorter textures made in place of longer ones and not
/// exchanged yet: for that time both are on the card.
pub const SHRINK_IN_FLIGHT: u64 = 64 << 20;

const _: () = assert!(KEEP_MOST + SHRINK_IN_FLIGHT < MARGIN_MIN);
// At the limit the title has filled all the free heap room it is told of, and
// the floor of the small content lies on top.
const _: () = assert!(SMALL_LEAST + SPARE_MOST + SHRINK_IN_FLIGHT + REUSE_KEEP < MARGIN_MIN);

/// The room of small dropped content (up to [`SMALL_MOST`]) and that of all
/// the rest the title let go of. A side may use what the other leaves free.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rooms {
    pub small: u64,
    pub large: u64,
}

impl Rooms {
    /// Nothing stays.
    pub const NONE: Self = Self { small: 0, large: 0 };

    /// What both sides hold at most together.
    pub const fn total(self) -> u64 {
        self.small.saturating_add(self.large)
    }
}

/// What stays free under the OS budget, and how much of what the title let go
/// of may stay, by the card's size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    /// The smallest share of the OS budget kept free of engine content.
    pub margin: u64,
    /// The most dropped content that stays.
    pub keep: u64,
}

impl Room {
    pub const USUAL: Room = Room { margin: MARGIN_MIN, keep: KEEP_MOST };
    /// A card of 8 GB or less. Windows gives the game about 7.1 GiB of such a
    /// card, and the usual margin takes more than a fifth of that away from the
    /// textures: the targets, the geometry and the ray tracing take what they
    /// need in any case. Visix, which is made on an 8 GB card, keeps 0.5 GiB
    /// free there; this keeps half as much again, and still more than a tenth.
    /// EH-Refined, measured on another, keeps 384 MiB of dropped content.
    pub const SMALL: Room = Room { margin: 768 << 20, keep: 384 << 20 };

    /// The most free heap room the title is told of: half the margin.
    const fn spare(self) -> u64 {
        self.margin / 2
    }
}

const _: () = assert!(Room::SMALL.keep + SHRINK_IN_FLIGHT < Room::SMALL.margin);
const _: () = assert!(Room::USUAL.spare() == SPARE_MOST);

/// Whether a card with `bytes` of its own memory is a small one: 8 GB and
/// less. A card of 10 GB says a little under 10 GiB.
pub const fn small_card(bytes: u64) -> bool {
    bytes != 0 && bytes < 9 << 30
}

/// The free heap room the title is told of beside `kept` bytes it is told are
/// free as well. Either may fail it for a moment: the free room is too broken
/// up, the kept bytes take some frames to come back. If both do, new heaps are
/// made for all of it, the shorter textures in flight on top: together they stay
/// inside the margin, so under the OS budget.
const fn spare_beside(room: Room, kept: u64, spare: u64) -> u64 {
    let left = (room.margin - SHRINK_IN_FLIGHT).saturating_sub(kept);
    let most = if left < room.spare() { left } else { room.spare() };
    if spare < most { spare } else { most }
}

const fn least(a: u64, b: u64) -> u64 {
    if a < b { a } else { b }
}

/// `most` bytes, a sixth of the title's limit when that is less, and never
/// more than half of what is free under it.
const fn share_of_free(most: u64, budget: u64, used: u64) -> u64 {
    least(least(most, budget / 6), budget.saturating_sub(used) / 2)
}

/// The most bytes of what the title let go of that stay for its next ask:
/// small dropped content on one side, larger content and the levels of a
/// lowered texture on the other. Together the card's
/// [`Room::keep`], or [`share_of_free`]
/// when that is less, a third of it for the small side, and there never less
/// than [`small_floor`]. `used` is without the retained bytes.
///
/// The title is told the retained bytes as free ([`Gauge::title_used`]), so
/// what it loads may need them: half stays free for the frame in which it
/// does, and the bound that follows gives back the rest. At the limit only
/// the floor of the small side is retained, inside the margin.
pub const fn keep_rooms(room: Room, os_budget: u64, budget: u64, used: u64) -> Rooms {
    let bound = share_of_free(room.keep, budget, used);
    let (third, floor) = (bound / 3, small_floor(os_budget, budget, used));
    Rooms { small: if third > floor { third } else { floor }, large: bound - third }
}

/// What small content keeps however full the card is: [`SMALL_LEAST`], less on
/// a small card, and never what is not left under the OS budget past
/// [`REUSE_KEEP`] and the replacements in flight. Nothing when the OS budget
/// does not cover the margin.
const fn small_floor(os_budget: u64, budget: u64, used: u64) -> u64 {
    let left = os_budget.saturating_sub(used).saturating_sub(REUSE_KEEP + SHRINK_IN_FLIGHT);
    least(least(SMALL_LEAST, budget / 6), left)
}

/// Whether small content has a room of its own. Measuring build: a flight with
/// the switch held off keeps one list of 1 GiB by age, as before the rooms.
pub(crate) fn small_apart() -> bool {
    ab_on!("kept-small-apart", true)
}

/// What the engine may not fill: a tenth of the OS budget, at least
/// [`MARGIN_MIN`]. `used` already counts everything the process holds, so
/// the margin is not for the driver's or the swap chain's bytes: it covers
/// what moves between two queries outside the allocator (acceleration
/// structures, PSOs, view-word buffers, driver growth), the OS budget
/// shrinking when another process asks (the compositor, a browser), and the
/// transient peaks of a streaming burst. Going over the OS budget makes the
/// video memory manager demote whole heaps to system memory (the GPU then
/// reads them over PCIe): a 10% band is the usual PC-title line, and 1.5 GiB
/// keeps a small card from running at the edge.
///
/// A small card keeps less ([`Room::SMALL`]).
pub const fn margin(room: Room, os_budget: u64) -> u64 {
    let tenth = os_budget / 10;
    if tenth > room.margin { tenth } else { room.margin }
}

/// The budget the engine sees: the OS budget less [`margin`], 0 when the OS
/// budget does not even cover the margin. The backend refuses such a card at the
/// start; in play it is published as [`NO_ROOM`].
pub const fn engine_budget(room: Room, os_budget: u64) -> u64 {
    os_budget.saturating_sub(margin(room, os_budget))
}

/// The most of the margin that memory marked to go first stands in for.
pub const LENT_MOST: u64 = 384 << 20;

/// What the title may use of the margin while `first_out` bytes are marked to
/// leave the card before anything else: never more than half of the margin, so
/// that the peaks the margin is for still fit under the budget by themselves.
const fn lent(room: Room, first_out: u64) -> u64 {
    let half = room.margin / 2;
    let most = if half < LENT_MOST { half } else { LENT_MOST };
    if first_out < most { first_out } else { most }
}

/// The engine's budget while Windows gives less than the margin: not 0, which
/// says that nobody published one, and less than the 64 KiB in which the title
/// counts its room. The title divides its use by it.
pub const NO_ROOM: u64 = 1;

/// The process's local usage now: the OS usage at the last query moved by
/// the allocator's heap bytes since then (up or down). Never below 0.
pub const fn estimate_used(usage_at_query: u64, heap_now: u64, heap_at_query: u64) -> u64 {
    if heap_now >= heap_at_query {
        usage_at_query.saturating_add(heap_now - heap_at_query)
    } else {
        usage_at_query.saturating_sub(heap_at_query - heap_now)
    }
}

impl Gauge {
    pub const fn new() -> Self {
        Self {
            budget: AtomicU64::new(0),
            used: AtomicU64::new(0),
            os_budget: AtomicU64::new(0),
            next_query_ms: AtomicU64::new(0),
            usage_at_query: AtomicU64::new(0),
            heap_at_query: AtomicU64::new(0),
            spare: AtomicU64::new(0),
            used_at_spare: AtomicU64::new(0),
            grown_past: AtomicU64::new(0),
            held_least: AtomicU64::new(0),
            kept: AtomicU64::new(0),
            small: AtomicBool::new(false),
            windows: AtomicU64::new(0),
            holes: AtomicU64::new(0),
            used_at_holes: AtomicU64::new(0),
            holes_read: AtomicBool::new(false),
            first_out: AtomicU64::new(0),
            none_kept: AtomicBool::new(false),
        }
    }

    /// Says that the card is a small one, before the first reading.
    pub fn set_small_card(&self, small: bool) {
        self.small.store(small, Ordering::Relaxed);
    }

    /// Whether the card is a small one.
    pub fn small_card(&self) -> bool {
        self.small.load(Ordering::Relaxed)
    }

    /// What stays free on this card.
    pub fn room(&self) -> Room {
        if self.small_card() { Room::SMALL } else { Room::USUAL }
    }

    /// [`engine_budget`] on this card.
    ///
    /// Memory that Windows moves out first stands in for a part of the margin:
    /// what is over the budget then costs the frame nothing.
    pub fn engine_budget(&self, os_budget: u64) -> u64 {
        match engine_budget(self.room(), os_budget) {
            0 => 0,
            bytes => bytes + lent(self.room(), self.first_out.load(Ordering::Relaxed)),
        }
    }

    /// Publish the bytes marked to leave the card first when it is full, which
    /// nobody uses (a small card alone marks any).
    pub fn publish_first_out(&self, bytes: u64) {
        self.first_out.store(bytes, Ordering::Relaxed);
    }

    /// Whether the OS budget is due at the monotonic time `now_ms`: true on the
    /// first call, on `news` that it changed, and once per
    /// [`BUDGET_QUERY_INTERVAL_MS`]. A due answer arms the next interval, so the
    /// caller must query when it gets true.
    pub fn budget_due(&self, now_ms: u64, news: bool) -> bool {
        let next = self.next_query_ms.load(Ordering::Relaxed);
        if !news && self.budget() != 0 && now_ms < next {
            return false;
        }
        self.next_query_ms.store(now_ms.saturating_add(BUDGET_QUERY_INTERVAL_MS), Ordering::Relaxed);
        true
    }

    /// Publish one OS reading: `os_budget` and `os_usage` from
    /// `QueryVideoMemoryInfo(LOCAL)`, `heap_now` the allocator's local heap
    /// bytes at the same moment (the base of the next estimates).
    pub fn publish_query(&self, os_budget: u64, os_usage: u64, heap_now: u64) {
        self.usage_at_query.store(os_usage, Ordering::Relaxed);
        self.heap_at_query.store(heap_now, Ordering::Relaxed);
        self.used.store(os_usage, Ordering::Relaxed);
        self.os_budget.store(os_budget, Ordering::Relaxed);
        self.budget.store(self.engine_budget(os_budget).max(NO_ROOM), Ordering::Relaxed);
    }

    /// Publish the Windows budget itself, before a governor's ceiling.
    pub fn publish_windows_budget(&self, bytes: u64) {
        self.windows.store(bytes, Ordering::Relaxed);
    }

    /// What Windows gives the process, whatever a governor says.
    fn windows_budget(&self) -> u64 {
        match self.windows.load(Ordering::Relaxed) {
            0 => self.os_budget.load(Ordering::Relaxed),
            bytes => bytes,
        }
    }

    /// Whether the process holds `percent` or more of what Windows gives it.
    pub fn filled(&self, percent: u64) -> bool {
        let budget = self.windows_budget();
        budget != 0 && self.used().saturating_mul(100) >= budget.saturating_mul(percent)
    }

    /// Whether at least `bytes` are free under what Windows gives.
    pub fn has_free(&self, bytes: u64) -> bool {
        self.used().saturating_add(bytes) <= self.windows_budget()
    }

    /// A small card so full that only what is needed now may be on it: at the
    /// title's limit and past it.
    pub fn critical(&self) -> bool {
        self.small_card() && self.filled(CRITICAL)
    }

    /// Publish the frames between two OS readings: `used` moves with the
    /// allocator's heap bytes ([`estimate_used`]).
    pub fn publish_heap(&self, heap_now: u64) {
        let used = estimate_used(
            self.usage_at_query.load(Ordering::Relaxed),
            heap_now,
            self.heap_at_query.load(Ordering::Relaxed),
        );
        self.used.store(used, Ordering::Relaxed);
    }

    /// Publish the free bytes inside the sampled-texture heaps and the bytes of
    /// those heaps (once a second).
    pub fn publish_spare(&self, bytes: u64, held: u64) {
        let used = self.used();
        let past = used.saturating_add(REUSE_KEEP) > self.os_budget.load(Ordering::Relaxed);
        let least = match self.held_least.load(Ordering::Relaxed) {
            _ if !past => 0,
            0 => held,
            least => least.min(held),
        };
        self.held_least.store(least, Ordering::Relaxed);
        self.grown_past.store(if past { held - least } else { 0 }, Ordering::Relaxed);
        self.used_at_spare.store(used, Ordering::Relaxed);
        self.spare.store(bytes, Ordering::Relaxed);
    }

    /// The free bytes inside the sampled-texture heaps, as last published.
    pub fn spare(&self) -> u64 {
        self.spare.load(Ordering::Relaxed)
    }

    /// Publish the room for loads into holes ([`LiveMark::read`]), several
    /// times a second: the title's loads into holes do not show in `used`.
    pub fn publish_holes(&self, bytes: u64) {
        self.used_at_holes.store(self.used(), Ordering::Relaxed);
        self.holes.store(bytes, Ordering::Relaxed);
        self.holes_read.store(true, Ordering::Relaxed);
    }

    /// The room for loads into holes, as last published.
    pub fn holes(&self) -> u64 {
        self.holes.load(Ordering::Relaxed)
    }

    /// What is left under the OS budget past [`REUSE_KEEP`]: the room
    /// [`reuse_room`] has for a load that fits no hole.
    pub fn left(&self) -> u64 {
        self.os_budget.load(Ordering::Relaxed).saturating_sub(self.used()).saturating_sub(REUSE_KEEP)
    }

    /// Publish the bytes held of what the title let go of: dropped content and
    /// the levels a lowering left in its texture.
    pub fn publish_kept(&self, bytes: u64) {
        self.kept.store(bytes, Ordering::Relaxed);
    }

    /// The PC is nearly out of commit, which card memory counts to: from now on
    /// (`true`) nothing the title let go of is held, as past its limit.
    pub fn keep_nothing(&self, nothing: bool) {
        self.none_kept.store(nothing, Ordering::Relaxed);
    }

    /// The most of those bytes to hold now ([`keep_rooms`]).
    pub fn keep_rooms(&self) -> Rooms {
        if self.none_kept.load(Ordering::Relaxed) {
            return Rooms::NONE;
        }
        let used = self.used().saturating_sub(self.kept.load(Ordering::Relaxed));
        if small_apart() {
            keep_rooms(self.room(), self.os_budget.load(Ordering::Relaxed), self.budget(), used)
        } else {
            Rooms { small: 0, large: share_of_free(1 << 30, self.budget(), used) }
        }
    }

    /// Publish both numbers as they are (tests and the engine-side tests of
    /// the getters).
    pub fn publish(&self, budget: u64, used: u64) {
        self.os_budget.store(budget, Ordering::Relaxed);
        self.budget.store(budget, Ordering::Relaxed);
        self.used.store(used, Ordering::Relaxed);
    }

    /// Bytes the engine may keep resident in local video memory.
    #[inline]
    pub fn budget(&self) -> u64 {
        self.budget.load(Ordering::Relaxed)
    }

    /// Bytes the process holds in local video memory.
    #[inline]
    pub fn used(&self) -> u64 {
        self.used.load(Ordering::Relaxed)
    }

    /// What the title's streaming is told it holds: [`Gauge::used`] less the
    /// free room in the sampled-texture heaps, which its next textures fill
    /// without another byte of card memory. Without this an eviction inside a
    /// shared heap gives the title nothing back, and at the limit it can
    /// admit nothing although there is room.
    ///
    /// At most half of the margin counts, less beside much kept
    /// content ([`spare_beside`]): when the room turns out too broken up and new
    /// heaps are made instead, the process still stays under the OS budget it was
    /// read against.
    ///
    /// Past the limit by more than that the title still keeps
    /// [`reuse_room`], so an eviction always gives something back. Up to the
    /// limit that room is the smaller of the two and changes nothing. With
    /// nothing left under the OS budget it is [`share_room`].
    ///
    /// With nothing left under the OS budget that room is next to nothing, and the
    /// title keeps [`hole_room`] as well: what it evicts it can load again
    /// into the holes, without a byte more of the card.
    ///
    /// What the title let go of and is still held does not count: it is given
    /// back when the title needs the room. That takes some frames for the levels
    /// of a lowered texture, so never more than [`keep_rooms`] is left out, also
    /// while more than that is on its way back.
    #[inline]
    pub fn title_used(&self) -> u64 {
        let kept = self.kept.load(Ordering::Relaxed).min(self.keep_rooms().total());
        let (all, spare) = (self.used(), spare_beside(self.room(), kept, self.spare()));
        let held = all.saturating_sub(kept).saturating_sub(spare);
        // Heaps made since the room was read took what no hole could.
        let grown = all.saturating_sub(self.used_at_spare.load(Ordering::Relaxed));
        let free = spare.saturating_sub(grown);
        let share = if self.holes_read.load(Ordering::Relaxed) { 0 } else { share_room(free, self.grown_past.load(Ordering::Relaxed)) };
        let room = reuse_room(self.os_budget.load(Ordering::Relaxed), all, free).max(share);
        // The same for the holes: a heap made since they were read took that room.
        let grown = all.saturating_sub(self.used_at_holes.load(Ordering::Relaxed));
        let holes = self.holes.load(Ordering::Relaxed).saturating_sub(grown);
        held.min(self.budget().saturating_sub(room.max(holes)))
    }
}

impl Default for Gauge {
    fn default() -> Self {
        Self::new()
    }
}

/// The gauge the backend writes and the adapter's getters read.
pub static GAUGE: Gauge = Gauge::new();

/// What an allocator reports to the backend's per-frame publish.
pub trait MemoryUsage {
    /// Bytes currently held in local (device) memory heaps.
    fn local_bytes(&self) -> u64;
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1 << 30;

    #[test]
    fn publish_then_read() {
        let g = Gauge::new();
        assert_eq!((g.budget(), g.used()), (0, 0));
        g.publish(8 << 30, 1 << 30);
        assert_eq!((g.budget(), g.used()), (8 << 30, 1 << 30));
    }

    #[test]
    fn nothing_is_kept_while_the_pc_is_nearly_out_of_memory() {
        let g = Gauge::new();
        g.publish_query(15 * GIB, 5 * GIB, 5 * GIB);
        g.publish_kept(GIB / 2);
        assert_eq!((g.keep_rooms().total(), g.title_used()), (KEEP_MOST, 5 * GIB - GIB / 2));
        g.keep_nothing(true);
        assert_eq!((g.keep_rooms().total(), g.title_used()), (0, 5 * GIB), "what is held counts until it is gone");
        g.keep_nothing(false);
        assert_eq!(g.keep_rooms().total(), KEEP_MOST);
    }

    #[test]
    fn budget_is_due_once_per_interval() {
        let g = Gauge::new();
        assert!(g.budget_due(10, false), "first call is due");
        g.publish(8 << 30, 0);
        assert!(!g.budget_due(11, false));
        assert!(!g.budget_due(10 + BUDGET_QUERY_INTERVAL_MS - 1, false));
        assert!(g.budget_due(10 + BUDGET_QUERY_INTERVAL_MS, false));
        assert!(!g.budget_due(11 + BUDGET_QUERY_INTERVAL_MS, false));
    }

    #[test]
    fn news_makes_the_budget_due_at_once() {
        let g = Gauge::new();
        assert!(g.budget_due(10, false));
        g.publish(8 << 30, 0);
        assert!(g.budget_due(20, true));
        assert!(!g.budget_due(21, false));
        assert!(!g.budget_due(19 + BUDGET_QUERY_INTERVAL_MS, false), "the interval starts at the news");
    }

    #[test]
    fn unpublished_budget_is_always_due() {
        let g = Gauge::new();
        assert!(g.budget_due(5, false));
        assert!(g.budget_due(6, false), "a failed query is retried at once");
    }

    #[test]
    fn the_margin_is_a_tenth_of_the_budget_or_one_and_a_half_gib() {
        // A 24 GiB card: the OS gives ~22.5 GiB, the engine ~20.2 GiB.
        let os = 22 * GIB + GIB / 2;
        assert_eq!(margin(Room::USUAL, os), os / 10);
        assert_eq!(engine_budget(Room::USUAL, os), os - os / 10);
        // An 8 GiB card: a tenth is under the floor.
        assert_eq!(margin(Room::USUAL, 7 * GIB), MARGIN_MIN);
        assert_eq!(engine_budget(Room::USUAL, 7 * GIB), 7 * GIB - MARGIN_MIN);
        // A budget that does not cover the margin is 0 (refused by the reader).
        assert_eq!(engine_budget(Room::USUAL, MARGIN_MIN), 0);
        assert_eq!(engine_budget(Room::USUAL, 0), 0);
    }

    #[test]
    fn used_follows_the_os_reading_and_the_heap_growth_between_readings() {
        let g = Gauge::new();
        g.publish_query(20 * GIB, 9 * GIB, 6 * GIB);
        assert_eq!(g.used(), 9 * GIB, "the OS usage counts every byte of the process");
        assert_eq!(g.budget(), engine_budget(Room::USUAL, 20 * GIB));
        g.publish_heap(6 * GIB + (512 << 20));
        assert_eq!(g.used(), 9 * GIB + (512 << 20), "a new heap adds its bytes at once");
        g.publish_heap(5 * GIB);
        assert_eq!(g.used(), 8 * GIB, "a released heap takes its bytes off");
        g.publish_query(20 * GIB, 10 * GIB, 5 * GIB);
        assert_eq!(g.used(), 10 * GIB, "the next reading replaces the estimate");
    }

    #[test]
    fn free_room_in_the_texture_heaps_is_not_used_memory_to_the_title() {
        let g = Gauge::new();
        let os = 15 * GIB;
        // At the title's limit, 200 MiB of it free inside texture heaps.
        g.publish_query(os, engine_budget(Room::USUAL, os), 9 * GIB);
        assert_eq!(g.title_used(), g.budget());
        g.publish_spare(200 << 20, 4 * GIB);
        assert_eq!(g.budget() - g.title_used(), 200 << 20);
        assert_eq!(g.used(), g.budget(), "the reserve still sees what is held");
        // The room is gone and heaps were made: no room, from any stale figure.
        g.publish_heap(9 * GIB + (200 << 20));
        assert_eq!(g.title_used(), g.budget());
        // However much is free, the process stays under the OS budget.
        g.publish_spare(8 * GIB, 4 * GIB);
        assert!(g.budget() + SPARE_MOST <= os - MARGIN_MIN / 2);
        assert_eq!(g.title_used(), g.used() - SPARE_MOST);
        g.publish(GIB, 0);
        assert_eq!(g.title_used(), 0, "never wraps");
    }

    /// The figure before [`reuse_room`]: all the title was told.
    fn room_before(g: &Gauge) -> u64 {
        g.budget().saturating_sub(g.used().saturating_sub(g.spare().min(SPARE_MOST)))
    }

    fn room(g: &Gauge) -> u64 {
        g.budget().saturating_sub(g.title_used())
    }

    const MIB: u64 = 1 << 20;

    #[test]
    fn up_to_the_limit_every_card_is_told_what_it_was_told() {
        // What Windows gives on cards of 8, 12, 16 and 24 GiB.
        for os in [7 * GIB, 11 * GIB, 12 * GIB + 700 * MIB, 15 * GIB, 22 * GIB + 512 * MIB] {
            for spare in [0, 5 * MIB, 200 * MIB, SPARE_MOST, 3 * GIB] {
                let g = Gauge::new();
                g.publish_spare(spare, 4 * GIB);
                let mut used = 0;
                while used <= engine_budget(Room::USUAL, os) {
                    g.publish_query(os, used, used);
                    assert_eq!(room(&g), room_before(&g), "os {os} used {used} spare {spare}");
                    used += 100 * MIB;
                }
            }
        }
    }

    #[test]
    fn past_the_limit_an_eviction_gives_room_and_the_room_stays_under_the_os_budget() {
        for os in [7 * GIB, 11 * GIB, 12 * GIB + 700 * MIB, 15 * GIB, 22 * GIB + 512 * MIB] {
            let mut over = 0;
            while engine_budget(Room::USUAL, os) + over <= os + GIB {
                let used = engine_budget(Room::USUAL, os) + over;
                let g = Gauge::new();
                g.publish_query(os, used, used);
                let mut last = 0;
                for spare in [0, 5 * MIB, 200 * MIB, SPARE_MOST, 3 * GIB] {
                    g.publish_spare(spare, 4 * GIB);
                    let now = room(&g);
                    assert!(now >= room_before(&g).max(last), "never less than before, nor less for more free room");
                    if used + REUSE_KEEP < os && spare > 0 {
                        assert!(now > 0, "os {os} used {used} spare {spare}");
                    }
                    let holes = spare.min(SPARE_MOST) / HOLE_SHARE;
                    if now > room_before(&g).max(holes) {
                        assert!(used + now + REUSE_KEEP <= os, "a load that fits no hole stays under the OS budget");
                    }
                    if used >= os {
                        assert_eq!(now, holes, "past the OS budget only the holes, a part a frame");
                    }
                    last = now;
                }
                over += 50 * MIB;
            }
        }
    }

    #[test]
    fn a_budget_windows_lowers_in_play_leaves_room_only_under_it() {
        let g = Gauge::new();
        g.publish_query(14 * GIB + 600 * MIB, 12 * GIB + 300 * MIB, 0);
        g.publish_spare(700 * MIB, 4 * GIB);
        assert_eq!(room(&g), room_before(&g));
        // Another program takes 1.9 GiB: over the limit, under the budget.
        g.publish_query(12 * GIB + 700 * MIB, 12 * GIB + 300 * MIB, 0);
        assert_eq!((room_before(&g), room(&g)), (0, 700 * MIB / HOLE_SHARE), "400 MiB under the budget is what is kept");
        g.publish_query(13 * GIB, 12 * GIB + 300 * MIB, 0);
        assert_eq!((room_before(&g), room(&g)), (0, 106 * MIB), "half of the 212 MiB left past it");
        // Then more than the process holds.
        g.publish_query(12 * GIB, 12 * GIB + 300 * MIB, 0);
        assert_eq!(room(&g), 700 * MIB / HOLE_SHARE, "the holes alone");
    }

    /// The holes hold no texture of the size that is asked, so each load makes
    /// a heap: they end at two, and heaps that go back make room for new ones.
    #[test]
    fn past_the_os_budget_the_texture_heaps_grow_by_two_blocks_at_most() {
        let block = 64 * MIB;
        let g = Gauge::new();
        let os = 7 * GIB;
        let read = |used, held| {
            g.publish_query(os, used, 0);
            g.publish_spare(400 * MIB, held);
            room(&g) > 0
        };
        assert!(read(os - GIB, GIB), "under the budget nothing is measured");
        assert!(read(os + GIB, 3 * GIB), "other memory came: this is where the growth starts");
        assert!(read(os + GIB + block, 3 * GIB + block));
        assert!(!read(os + GIB + 2 * block, 3 * GIB + 2 * block));
        assert!(!read(os + 3 * GIB, 3 * GIB + 2 * block));
        assert!(read(os + GIB, 3 * GIB + block), "one went back");
        assert!(read(os, 3 * GIB - 4 * block));
        assert!(!read(os, 3 * GIB - 2 * block), "counted from the fewest");
        assert!(read(os - GIB, 4 * GIB) && read(os, 4 * GIB), "room in between: from the start");
        // A heap made since the reading takes its bytes off at once.
        g.publish_heap(400 * MIB);
        assert_eq!(room(&g), 0);
    }

    #[test]
    fn the_room_for_dropped_content_is_a_share_and_half_of_what_is_free() {
        let rooms = |budget, used| keep_rooms(Room::USUAL, budget + MARGIN_MIN, budget, used);
        let of = |small, large| Rooms { small: small * MIB, large: large * MIB };
        assert_eq!(rooms(20 * GIB, 0), of(384, 768));
        assert_eq!(rooms(20 * GIB, 0).total(), KEEP_MOST);
        assert_eq!(rooms(6 * GIB, 0).total(), GIB, "a sixth of the limit");
        assert_eq!(rooms(12 * GIB, 12 * GIB - 1800 * MIB), of(300, 600), "half of what is free");
        // What is held already does not count against itself.
        let g = Gauge::new();
        g.publish_query(13 * GIB + GIB / 2, 12 * GIB - 800 * MIB, 0);
        g.publish_kept(GIB);
        assert_eq!(g.keep_rooms(), of(304, 608));
    }

    #[test]
    fn small_content_keeps_its_floor_on_a_full_card_and_never_past_the_os_budget() {
        let rooms = |os, used| keep_rooms(Room::USUAL, os, engine_budget(Room::USUAL, os), used);
        let floor = Rooms { small: SMALL_LEAST, large: 0 };
        for os in [7 * GIB, 11 * GIB, 12 * GIB + 700 * MIB, 15 * GIB, 22 * GIB + 512 * MIB] {
            let limit = engine_budget(Room::USUAL, os);
            assert_eq!(rooms(os, limit), floor, "at the limit");
            assert_eq!(rooms(os, limit + SPARE_MOST), floor, "all the free heap room taken as well");
            // The floor is on top: the large side has what the bound gives it.
            assert_eq!(rooms(os, limit - 600 * MIB), Rooms { small: SMALL_LEAST, large: 200 * MIB });
            // Past the limit it goes before the OS budget is reached.
            let mut used = limit;
            while used <= os + GIB {
                let kept = rooms(os, used).total();
                assert!(kept == 0 || used + kept + SHRINK_IN_FLIGHT + REUSE_KEEP <= os, "os {os} used {used}");
                used += 50 * MIB;
            }
            assert_eq!(rooms(os, os), Rooms::NONE);
        }
        // A budget that does not cover the margin, or that leaves next to nothing.
        for os in [0, GIB, MARGIN_MIN] {
            assert_eq!(rooms(os, 0), Rooms::NONE);
        }
        assert!(rooms(MARGIN_MIN + 60 * MIB, 0).small <= 10 * MIB, "a sixth of the limit");
    }

    #[test]
    fn what_the_title_let_go_of_is_free_to_it_up_to_the_bound() {
        let g = Gauge::new();
        g.publish_query(15 * GIB, 10 * GIB, 10 * GIB);
        g.publish_kept(GIB / 2);
        assert_eq!(g.title_used(), 9 * GIB + GIB / 2);
        assert_eq!(g.used(), 10 * GIB, "the reserve still sees what is held");
        // More than the bound is on its way back and not there yet.
        for kept in [KEEP_MOST, 2 * GIB, 11 * GIB] {
            g.publish_kept(kept);
            assert_eq!(g.title_used(), 10 * GIB - KEEP_MOST, "kept {kept}");
        }
        // At the limit the floor of the small content is free to it as well.
        let limit = engine_budget(Room::USUAL, 15 * GIB);
        g.publish_query(15 * GIB, limit + SMALL_LEAST, 0);
        g.publish_kept(SMALL_LEAST);
        assert_eq!(g.title_used(), limit);
        g.publish_query(15 * GIB, 0, 0);
        assert_eq!(g.title_used(), 0, "never wraps");
    }

    /// The title fills all it is told of before anything came back, no load
    /// finds a hole, and the shorter textures in flight are held twice.
    #[test]
    fn all_the_room_told_at_once_stays_under_the_os_budget() {
        for os in [7 * GIB, 11 * GIB, 12 * GIB + 700 * MIB, 15 * GIB, 22 * GIB + 512 * MIB] {
            for kept in [0, 100 * MIB, SMALL_LEAST, GIB / 2, KEEP_MOST, 3 * GIB] {
                for spare in [0, 200 * MIB, 500 * MIB, SPARE_MOST, 3 * GIB] {
                    let mut used = kept;
                    while used + SHRINK_IN_FLIGHT <= os {
                        let g = Gauge::new();
                        g.publish_query(os, used, used);
                        g.publish_spare(spare, 4 * GIB);
                        g.publish_kept(kept);
                        let holes = spare.min(SPARE_MOST) / HOLE_SHARE;
                        assert!(
                            used + room(&g) + SHRINK_IN_FLIGHT <= os || room(&g) <= holes,
                            "os {os} used {used} kept {kept} spare {spare}"
                        );
                        used += 100 * MIB;
                    }
                }
            }
        }
    }

    #[test]
    fn a_frame_that_loads_half_the_free_room_stays_inside_the_limit_and_the_floor() {
        let budget = engine_budget(Room::USUAL, 15 * GIB);
        let mut used = 0;
        while used <= budget {
            let after = used + keep_rooms(Room::USUAL, 15 * GIB, budget, used).total() + (budget - used) / 2;
            assert!(after <= budget + SMALL_LEAST, "used {used}");
            used += 100 * MIB;
        }
    }

    /// The play log of a 10 GiB card: Windows moved memory out, the budget the
    /// title is told went to 8637 MiB with 8500 held, and 0.86 GiB of what the
    /// title had dropped was free inside the texture heaps.
    #[test]
    fn with_nothing_left_under_the_budget_the_holes_are_still_room() {
        let g = Gauge::new();
        g.publish_query(8637 * MIB, 8500 * MIB, 6000 * MIB);
        g.publish_spare(880 * MIB, 4 * GIB);
        assert_eq!((g.left(), room(&g)), (0, SPARE_MOST / HOLE_SHARE), "next to nothing of what it dropped comes back");
        g.publish_holes(HOLE_ROOM);
        assert_eq!(room(&g), HOLE_ROOM);
        assert_eq!(g.used(), 8500 * MIB, "the reserve still sees what is held");
        // A load that fit no hole made a heap: that was the room.
        g.publish_heap(6000 * MIB + 16 * MIB);
        assert_eq!(room(&g), HOLE_ROOM - 16 * MIB);
        g.publish_heap(6064 * MIB);
        assert_eq!(room(&g), 0, "and the share without a reading is not added");
        // Where the budget has more room than that, it is the room as before.
        g.publish_query(9400 * MIB, 8500 * MIB, 6064 * MIB);
        g.publish_spare(880 * MIB, 4 * GIB);
        g.publish_holes(HOLE_ROOM);
        assert_eq!(room(&g), room_before_holes(&g));
        assert!(room(&g) > HOLE_ROOM);
    }

    /// The room without the holes: [`reuse_room`] alone.
    fn room_before_holes(g: &Gauge) -> u64 {
        let other = Gauge::new();
        other.publish_query(g.os_budget.load(Ordering::Relaxed), g.used(), 0);
        other.publish_spare(g.spare(), 4 * GIB);
        room(&other)
    }

    #[test]
    fn the_room_in_the_holes_is_half_of_them_up_to_a_block() {
        let (live, mark) = (2 * GIB, 2 * GIB + GIB / 2);
        assert_eq!(hole_room(0, live, mark), 0);
        assert_eq!(hole_room(10 * MIB, live, mark), 5 * MIB);
        assert_eq!(hole_room(GIB, live, mark), HOLE_ROOM);
        // Up to what the title held, and no further.
        assert_eq!(hole_room(GIB, mark - 24 * MIB, mark), 24 * MIB);
        assert_eq!(hole_room(GIB, mark, mark), 0);
        assert_eq!(hole_room(GIB, mark + GIB, mark), 0, "never wraps");
        assert_eq!(hole_room(GIB, live, u64::MAX), HOLE_ROOM);
    }

    /// The play log of a freeze: with nothing left under the budget the title
    /// evicted 1.1 GiB for a new scene, its heaps stayed as large, and it was
    /// told of no room for a minute while a script waited for its content.
    #[test]
    fn what_the_title_evicted_it_may_load_again_however_full_the_card() {
        let mut mark = LiveMark::new();
        let usable = GIB;
        // The world loads while the budget has room: the mark follows.
        for live in [GIB, 2 * GIB, 2 * GIB + 500 * MIB] {
            mark.read(MIB, usable, live, u64::MAX);
        }
        assert_eq!(mark.mark(), 2 * GIB + 500 * MIB);
        // The card is full: nothing more than that.
        assert_eq!(mark.read(0, usable, 2 * GIB + 500 * MIB, u64::MAX), 0);
        assert_eq!(mark.read(0, usable, 2 * GIB + 540 * MIB, u64::MAX), 0);
        assert_eq!(mark.mark(), 2 * GIB + 500 * MIB, "with nothing left the mark stays");
        // The scene changes: 1.1 GiB go, and come back a block at a time.
        let mut live = GIB + 400 * MIB;
        let mut asks = 0;
        while mark.read(0, usable, live, u64::MAX) > 0 {
            live += mark.read(0, usable, live, u64::MAX);
            asks += 1;
        }
        assert_eq!(live, 2 * GIB + 500 * MIB, "all of it");
        assert!(asks < 30, "{asks}");
        // Nor does the mark fall while the budget has room again.
        assert_eq!(mark.read(GIB, usable, GIB, u64::MAX), HOLE_ROOM);
        assert_eq!(mark.mark(), 2 * GIB + 500 * MIB);
    }

    /// The play log of a 10 GiB card: 9042 MiB from Windows; while the save
    /// loaded the title held 2631 MiB of streamed content, and in play 6273 MiB
    /// were on the card beside the streamed heaps.
    #[test]
    fn the_title_loads_back_what_fits_beside_the_rest_of_the_card() {
        let (os, beside, heaps) = (9042 * MIB, 6273 * MIB, 3155 * MIB);
        let fit = content_fit(os, beside + heaps, heaps);
        assert_eq!(fit, (9042 - 6273) * MIB / 4 * 3, "three quarters of what the budget leaves the streamed heaps");
        assert_eq!(content_fit(os, beside + 2 * heaps, 2 * heaps), fit, "however large the heaps are");
        assert_eq!(content_fit(os, os + heaps + GIB, heaps), 0, "never wraps");
        let mut mark = LiveMark::new();
        mark.read(MIB, GIB, 2631 * MIB, u64::MAX);
        // The scene asks for all of it again: it comes back as far as it fits.
        let mut live = 1651 * MIB;
        while mark.read(0, GIB, live, fit) > 0 {
            live += mark.read(0, GIB, live, fit);
        }
        assert_eq!(live, fit);
        assert_eq!(mark.mark(), 2631 * MIB, "the mark stays for a card with more room");
        // The render targets are made smaller: more fits, up to the mark.
        assert_eq!(mark.read(0, GIB, live, fit + 24 * MIB), 24 * MIB);
        assert_eq!(mark.read(0, GIB, 2631 * MIB, 3 * GIB), 0);
    }

    #[test]
    fn half_of_what_the_title_held_comes_back_whatever_the_card_holds() {
        let mut mark = LiveMark::new();
        mark.read(MIB, GIB, 2 * GIB, u64::MAX);
        // Another program took the card: nothing fits.
        assert_eq!(mark.most(0), GIB);
        assert_eq!(mark.read(0, GIB, GIB - 10 * MIB, 0), 10 * MIB);
        assert_eq!(mark.read(0, GIB, GIB, 0), 0);
        assert_eq!((mark.most(GIB + MIB), mark.most(3 * GIB)), (GIB + MIB, 2 * GIB));
    }

    #[test]
    fn the_first_reading_is_the_mark_whatever_is_left() {
        let mut mark = LiveMark::new();
        assert_eq!(mark.read(0, GIB, 300 * MIB, u64::MAX), 0);
        assert_eq!(mark.mark(), 300 * MIB);
        assert_eq!(mark.read(0, GIB, 250 * MIB, u64::MAX), 50 * MIB);
        mark.read(0, GIB, 400 * MIB, u64::MAX);
        assert_eq!(mark.mark(), 300 * MIB, "nothing left: it stays");
        mark.read(1, GIB, 400 * MIB, u64::MAX);
        assert_eq!(mark.mark(), 400 * MIB);
    }

    #[test]
    fn a_card_of_8_gb_and_less_is_a_small_one() {
        // (What cards of 6, 8, 10 and 12 GB say of themselves, in MiB.)
        assert_eq!([5_954, 7_957, 8_188, 9_994, 12_049].map(|mib| small_card(mib * MIB)), [true, true, true, false, false]);
        assert!(!small_card(0), "not known");
    }

    #[test]
    fn a_small_card_gives_the_title_half_of_the_margin_more() {
        let g = Gauge::new();
        assert!(!g.small_card() && g.room() == Room::USUAL, "nobody said so");
        let os = 7 * GIB + 100 * MIB;
        g.publish_query(os, 5 * GIB, 5 * GIB);
        let usual = g.budget();
        g.set_small_card(true);
        g.publish_query(os, 5 * GIB, 5 * GIB);
        assert_eq!(g.budget() - usual, 768 * MIB);
        assert_eq!(os - g.budget(), 768 * MIB);
        assert_eq!(g.engine_budget(768 * MIB), 0);
    }

    /// [`all_the_room_told_at_once_stays_under_the_os_budget`] and
    /// [`past_the_limit_an_eviction_gives_room_and_the_room_stays_under_the_os_budget`]
    /// with the small card's margin.
    #[test]
    fn a_small_card_stays_under_the_os_budget_too() {
        for os in [3 * GIB, 5 * GIB + 200 * MIB, 6 * GIB + 300 * MIB, 7 * GIB, 7 * GIB + 300 * MIB, 8 * GIB] {
            for kept in [0, 100 * MIB, 512 * MIB, GIB, 3 * GIB] {
                for spare in [0, 5 * MIB, 200 * MIB, 384 * MIB, 500 * MIB, 3 * GIB] {
                    let mut used = kept;
                    while used <= os + GIB {
                        let g = Gauge::new();
                        g.set_small_card(true);
                        g.publish_query(os, used, used);
                        g.publish_spare(spare, 3 * GIB);
                        g.publish_kept(kept);
                        let now = room(&g);
                        let holes = spare / HOLE_SHARE;
                        if used + SHRINK_IN_FLIGHT <= os {
                            assert!(used + now + SHRINK_IN_FLIGHT <= os || now <= holes, "os {os} used {used} kept {kept} spare {spare}");
                        }
                        if kept == 0 && spare > 0 && used + REUSE_KEEP < os {
                            assert!(now > 0, "an eviction gives room: os {os} used {used} spare {spare}");
                        }
                        if used >= os + kept {
                            assert!(now <= holes, "past the OS budget only the holes, a part a frame");
                        }
                        used += 50 * MIB;
                    }
                }
            }
        }
    }

    #[test]
    fn a_small_card_at_its_limit_is_critical_and_no_other_one() {
        let os = 7 * GIB + 100 * MIB;
        let g = Gauge::new();
        g.publish_query(os, os, os);
        assert!(!g.critical() && g.filled(100) && !g.filled(101), "a larger one never is");
        g.set_small_card(true);
        assert!(g.critical());
        g.publish_query(os, os / 100 * 85, 0);
        assert!(!g.critical() && g.has_free(GIB) && !g.has_free(2 * GIB));
        // A governor's ceiling is not what Windows gives.
        g.publish_query(5 * GIB, 5 * GIB, 0);
        g.publish_windows_budget(os);
        assert!(!g.critical() && g.has_free(2 * GIB));
        assert!(!Gauge::new().filled(0), "nothing read yet");
    }

    /// The holes are room for a small card too, and one no governor takes away.
    #[test]
    fn a_small_card_loads_back_into_its_holes_under_a_governor_s_ceiling() {
        let os = 7 * GIB;
        let g = Gauge::new();
        g.set_small_card(true);
        g.publish_windows_budget(os);
        g.publish_query(os - 256 * MIB, os - 300 * MIB, 0);
        g.publish_spare(384 * MIB, 3 * GIB);
        assert_eq!((g.left(), room(&g)), (0, 384 * MIB / HOLE_SHARE));
        g.publish_holes(HOLE_ROOM);
        assert_eq!(room(&g), HOLE_ROOM);
        assert!(g.critical(), "and it is full all the same");
    }

    #[test]
    fn what_goes_first_stands_in_for_a_part_of_the_margin() {
        let os = 7 * GIB;
        let g = Gauge::new();
        g.set_small_card(true);
        assert_eq!(g.engine_budget(os), os - 768 * MIB);
        g.publish_first_out(100 * MIB);
        assert_eq!(g.engine_budget(os), os - 668 * MIB);
        g.publish_first_out(2 * GIB);
        assert_eq!(g.engine_budget(os), os - 384 * MIB, "half of the margin stays");
        assert_eq!(g.engine_budget(700 * MIB), 0, "nothing to lend");
        g.publish_first_out(0);
        g.publish_query(os, 0, 0);
        assert_eq!(g.budget(), os - 768 * MIB);
    }

    #[test]
    fn the_estimate_never_wraps() {
        assert_eq!(estimate_used(GIB, 0, 4 * GIB), 0);
        assert_eq!(estimate_used(u64::MAX - 1, 10, 0), u64::MAX);
    }
}
