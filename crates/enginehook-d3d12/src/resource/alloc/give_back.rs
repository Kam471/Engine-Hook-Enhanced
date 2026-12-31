//! Memory that goes back: placed resources the GPU is done with, freed on the
//! reserve thread, and everything unused at once when Windows refuses a heap
//! for lack of memory. Where the lack is of promised memory, RAM plus page file, the
//! request is then asked again for a short while.

use std::fmt::Write as _;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::{Duration, Instant};

use enginehook_contract::commit_wait::Refused;
use enginehook_contract::refusal::Refusal;
use enginehook_core::budget::{GAUGE, MemoryUsage};
use enginehook_telemetry::count;

use super::{ALLOC_HEAP_CREATE, commit_limit};
use super::heaps::{Allocator, HeapCategory, PlacedResource, pool_block_bytes, pool_key};
use crate::heap::HeapKind;

/// Windows had no memory for a heap (`E_OUTOFMEMORY`). Never leaves the
/// allocator: a request that meets it twice answers [`ALLOC_HEAP_CREATE`].
pub(super) const HEAP_NO_MEMORY: Refusal = Refusal::new("alloc-heap-no-memory");

/// Waits until the release thread dropped what it was handed before the call;
/// answers how many objects those were.
type Settle = Box<dyn Fn() -> usize + Send + Sync>;

/// The allocator's part.
#[derive(Default)]
pub(super) struct GiveBack {
    /// Placed resources the GPU is done with ([`Allocator::free_later`]).
    retired: Mutex<Vec<PlacedResource>>,
    /// Set once by the backend; without it (tests) nothing is on its way.
    settle: OnceLock<Settle>,
    /// Refused requests take turns, so none takes what another gave back.
    turn: Mutex<()>,
    /// Requests Windows refused, and how many of them the gauge has told.
    refused: AtomicU32,
    told: AtomicU32,
}

/// The heap a request waits for.
#[derive(Clone, Copy, Debug)]
pub(super) struct Wanted {
    pub(super) class: HeapKind,
    pub(super) category: HeapCategory,
    pub(super) bytes: u64,
    /// The pool it is a block of; `None`: a heap of its own.
    pub(super) pool: Option<usize>,
}

/// What one refusal gave back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Freed {
    /// Objects the release thread dropped meanwhile, and the wait for them.
    pub(super) released: usize,
    waited: Duration,
    /// Empty blocks, and their bytes.
    pub(super) blocks: u32,
    pub(super) bytes: u64,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Allocator {
    /// [`Allocator::free_placed`] on the reserve thread, woken for it: for a
    /// caller on a title thread, where the resource's release and an emptied
    /// surplus block's heap release (a kernel video-memory free) do not
    /// belong. The caller guarantees the same as for `free`: the GPU is done
    /// with every item. The bytes count as used until the thread frees them.
    /// Without the thread (tests) they wait for [`Allocator::free_retired`]
    /// or the allocator's own drop.
    pub fn free_later(&self, items: impl IntoIterator<Item = PlacedResource>) {
        lock(&self.give_back().retired).extend(items);
        self.reserve_wake().wake();
    }

    /// Frees everything [`Allocator::free_later`] took so far: the reserve
    /// thread at each wake and tick, and a refused request.
    pub(crate) fn free_retired(&self) {
        let items = std::mem::take(&mut *lock(&self.give_back().retired));
        self.free_now(items);
    }

    /// Frees `items` here.
    pub(super) fn free_now(&self, items: Vec<PlacedResource>) {
        for item in items {
            count!(super::RETIRED_FREE, item.allocation.size());
            if let Err(why) = self.free_placed(item) {
                // The range came from this allocator and is freed once: a
                // bookkeeping defect, never a GPU hazard.
                tracing::error!(why = why.name(), "retired range not returned");
            }
        }
    }

    /// How a refused request waits for the release thread; once.
    pub(in crate::resource) fn settle_with(&self, settle: impl Fn() -> usize + Send + Sync + 'static) {
        let _ = self.give_back().settle.set(Box::new(settle));
    }

    /// Runs `make`, which answers a request with the heap `wanted` or with
    /// room in its pool. When Windows has no memory for the heap, what nobody
    /// uses goes back and `make` runs once more; refused again with too little
    /// left to promise, it runs again for a short while.
    #[inline]
    pub(super) fn with_memory<T>(&self, wanted: Wanted, make: impl Fn() -> Result<T, Refusal>) -> Result<T, Refusal> {
        match make() {
            Err(HEAP_NO_MEMORY) => self.after_a_refusal(wanted, make),
            answer => answer,
        }
    }

    #[cold]
    #[inline(never)]
    fn after_a_refusal<T>(&self, wanted: Wanted, make: impl Fn() -> Result<T, Refusal>) -> Result<T, Refusal> {
        let state = self.give_back();
        // First: the reserve makes no heap from here on.
        state.refused.fetch_add(1, Ordering::SeqCst);
        let _turn = lock(&state.turn);
        let held = self.local_bytes();
        let freed = self.free_unused(wanted.pool);
        let (answer, told) = match make() {
            Err(HEAP_NO_MEMORY) => commit_limit::again(wanted.bytes, HEAP_NO_MEMORY, || {
                make().map_err(|why| if why == HEAP_NO_MEMORY { Refused::Commit(why) } else { Refused::Other(why) })
            }),
            answer => (answer, None),
        };
        let second = answer.is_ok() && told.is_none();
        let line = || {
            let mut out = line(wanted, freed, [held, self.local_bytes()], [GAUGE.used(), GAUGE.budget()], second);
            if let Some(told) = told {
                let _ = write!(out, " {told}");
            }
            out
        };
        match answer {
            Ok(made) => {
                enginehook_telemetry::every!(64, tracing::warn!(target: "enginehook::resource", "{}", line()););
                Ok(made)
            }
            Err(HEAP_NO_MEMORY) => {
                tracing::error!(target: "enginehook::resource", "{}", line());
                Err(ALLOC_HEAP_CREATE)
            }
            Err(other) => Err(other),
        }
    }

    /// Gives back what nobody uses: what is on its way out already, then the
    /// empty blocks. The pool `asked` keeps one, for the request that asks.
    /// Waits for the release thread only, never for the GPU.
    pub(super) fn free_unused(&self, asked: Option<usize>) -> Freed {
        let from = Instant::now();
        let released = self.give_back().settle.get().map_or(0, |settle| settle());
        let mut freed = Freed { released, waited: from.elapsed(), ..Freed::default() };
        self.free_retired();
        self.free_idle_build_blocks();
        for i in 0..self.pool_count() {
            let block_bytes = pool_block_bytes(self.block_bytes(), pool_key(i));
            let empty = self.pool(i).empty_blocks();
            let gone = self.trim(i, block_bytes, empty.saturating_sub(u32::from(asked == Some(i))));
            freed.blocks += gone;
            freed.bytes += u64::from(gone) * block_bytes;
        }
        freed
    }

    /// Whether Windows refused a heap since the gauge last told of one.
    pub(in crate::resource) fn refusal_to_tell(&self) -> bool {
        let state = self.give_back();
        state.refused.load(Ordering::Relaxed) != state.told.load(Ordering::Relaxed)
    }

    /// Runs `publish`, which tells the gauge that there is no room. A refusal
    /// that comes meanwhile is still to tell.
    pub(in crate::resource) fn tell_refusals<T, E>(&self, publish: impl FnOnce() -> Result<T, E>) -> Result<T, E> {
        let state = self.give_back();
        let now = state.refused.load(Ordering::SeqCst);
        let told = publish()?;
        state.told.store(now, Ordering::SeqCst);
        Ok(told)
    }
}

/// The log's line of one refusal.
fn line(wanted: Wanted, freed: Freed, [held, holds]: [u64; 2], [used, limit]: [u64; 2], worked: bool) -> String {
    let mib = |bytes: u64| bytes >> 20;
    let Wanted { class, category, bytes, .. } = wanted;
    format!(
        "Windows has no memory for a heap of {} MiB ({class:?} {category:?}). Given back: {} empty heaps of {} MiB in all, \
         after {} objects on their way out ({:.1} ms). Heaps on the card {} MiB, then {} MiB; the game used {} MiB at its last frame, its limit was {} MiB. {}",
        mib(bytes),
        freed.blocks,
        mib(freed.bytes),
        freed.released,
        freed.waited.as_secs_f64() * 1e3,
        mib(held),
        mib(holds),
        mib(used),
        mib(limit),
        if worked { "The second try worked." } else { "Refused again." },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_says_what_was_asked_what_went_back_and_how_it_ended() {
        const MIB: u64 = 1 << 20;
        let wanted = Wanted { class: HeapKind::Default, category: HeapCategory::Textures, bytes: 64 * MIB, pool: Some(0) };
        let freed = Freed { released: 130, waited: Duration::from_micros(2_600), blocks: 3, bytes: 80 * MIB };
        assert_eq!(
            line(wanted, freed, [9000 * MIB, 8984 * MIB], [11_000 * MIB, 10_900 * MIB], true),
            "Windows has no memory for a heap of 64 MiB (Default Textures). Given back: 3 empty heaps of 80 MiB in all, \
             after 130 objects on their way out (2.6 ms). Heaps on the card 9000 MiB, then 8984 MiB; the game used 11000 MiB \
             at its last frame, its limit was 10900 MiB. The second try worked."
        );
        assert!(line(wanted, freed, [0; 2], [0; 2], false).ends_with("Refused again."));
    }
}
