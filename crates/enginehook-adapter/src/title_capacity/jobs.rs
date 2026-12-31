//! The title's pool of jobs: in the measuring build, how many it holds and the most
//! that were ever out at once.
//!
//! Every job of the title's worker threads takes an entry of this pool. With none
//! left the asker waits and breaks after 10,000 looks, and workers ask too, so
//! this must stay far from the pool's end. Reads only: nothing is patched.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

/// The pool's fields: its number of entries, those out now, their words.
const ENTRIES: usize = 0x0C;
const OUT: usize = 0x10;
const WORDS: usize = 0x28;
/// The word of entry `i` before its first use is `i + FRESH`: the next entry,
/// generation 1. The last one's says "no next".
const FRESH: u32 = 0x2_0001;
const FRESH_LAST: u32 = 0x3_FFFE;

/// The address of the pool's address in the loaded image (0: not installed).
static POOL: AtomicUsize = AtomicUsize::new(0);
/// The most of all samples: after 32,767 returns a word's generation starts
/// again, so a single one could look new.
static MOST: AtomicU32 = AtomicU32::new(0);

pub(super) fn set_facts(pool: usize) {
    POOL.store(pool, Ordering::Release);
}

/// The most entries ever out at once, from the words of a pool of `entries`.
/// The free list starts in order and gives back what came last first, so an
/// entry is used for the first time only when all before it are out; from
/// then on its word is a mark or of a later generation.
pub(super) fn most_out(entries: u32, word: impl Fn(u32) -> u32) -> u32 {
    let fresh = |entry: u32| if entry + 1 == entries { FRESH_LAST } else { entry + FRESH };
    (0..entries).rev().find(|entry| word(*entry) != fresh(*entry)).map_or(0, |entry| entry + 1)
}

/// The measuring build's line; `None` before the title made the pool.
pub fn line() -> Option<String> {
    let at = POOL.load(Ordering::Acquire);
    if at == 0 {
        return None;
    }
    // SAFETY: the title's pointer to its pool (verified row), set once the pool
    // is made and set to 0 at the title's end; read only.
    let pool = unsafe { (at as *const usize).read_volatile() };
    if pool == 0 {
        return None;
    }
    // SAFETY: the pool and its words live until the title's end. The title writes them
    // while we read: a sample, each load whole.
    let load = |at: usize| unsafe { (*(at as *const AtomicU32)).load(Ordering::Relaxed) };
    // SAFETY: as above.
    let words = unsafe { ((pool + WORDS) as *const usize).read_volatile() };
    let entries = load(pool + ENTRIES);
    let most = most_out(entries, |entry| load(words + 4 * entry as usize));
    let most = MOST.fetch_max(most, Ordering::Relaxed).max(most);
    Some(render(entries, load(pool + OUT), most))
}

pub(super) fn render(entries: u32, out: u32, most: u32) -> String {
    let share = f64::from(most) * 100.0 / f64::from(entries.max(1));
    format!("job-pool entries={entries} out={out} most={most}({share:.1}%)")
}
