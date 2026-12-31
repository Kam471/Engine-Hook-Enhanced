//! How full the title's two job pools with more room are, for the log. (Origin:
//! NOTICE.) The pools of vehicles' points and of loaded textures are
//! [`crate::title_pools`]'s.
//!
//! **Jobs.** A job has its place in a pool from when it is written down until it is
//! done. Who finds none free looks again for a second, and then the title stops
//! itself (+0x54a19). While much is loaded, all who should do the jobs may be
//! waiting for a place themselves. Most jobs somebody waits for take a place in a
//! second pool too, where the title stops itself at once (+0x54d4e). Both counts
//! come from the title's own list of pools, so it is asked first.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

use super::plan::{JOB_POOLS, JOB_TIMES};

/// In a pool: how many places there are, and how many are in use.
const COUNT: usize = 0xC;
const USED: usize = 0x10;

const ALL: usize = JOB_POOLS;
/// Where the title has each pool's address, as [`ROWS`].
static AT: [AtomicUsize; ALL] = [const { AtomicUsize::new(0) }; ALL];
/// The most in use when a frame ended.
static MOST: [AtomicU32; ALL] = [const { AtomicU32::new(0) }; ALL];
const ROWS: [(&str, &str); ALL] = [
    ("jobs_5b7b100", "jobs"),
    ("jobs_waited_for_5b7b080", "jobs waited for"),
];

pub(super) fn set(at: &[(&str, usize)]) {
    for (place, (row, _)) in AT.iter().zip(ROWS) {
        if let Some((_, at)) = at.iter().find(|(name, _)| *name == row) {
            place.store(*at, Relaxed);
        }
    }
}

/// The title's lookup of a pool's count: its list, the list's length, the pool's
/// name as a number, the count without an entry.
type Lookup = unsafe extern "system" fn(*const usize, u32, u32, u32) -> u32;
/// The lookup's address, and the most places of each job pool, as in [`ROWS`].
static LOOKUP: AtomicUsize = AtomicUsize::new(0);
static JOBS_MOST: [AtomicU32; JOB_POOLS] = [const { AtomicU32::new(0) }; JOB_POOLS];

/// How many places a job pool gets that would have `own`; never fewer.
fn room(own: u32, most: u32) -> u32 {
    own.saturating_mul(JOB_TIMES).min(most).max(own)
}

extern "system" fn places<const N: usize>(list: *const usize, length: u32, name: u32, without: u32) -> u32 {
    // SAFETY: the title's own function, with what its caller gave.
    let own = unsafe { std::mem::transmute::<usize, Lookup>(LOOKUP.load(Relaxed))(list, length, name, without) };
    let room = room(own, JOBS_MOST[N].load(Relaxed));
    tracing::info!("title-capacity: {room} places for {} (title {own})", ROWS[N].1);
    room
}

/// The function to call in place of `lookup` for the job pool of the row `name`,
/// with at most `most` places; `None`: no such row.
pub(super) fn jobs(name: &str, lookup: usize, most: u32) -> Option<usize> {
    let at = ROWS.iter().position(|(row, _)| *row == name)?;
    LOOKUP.store(lookup, Relaxed);
    JOBS_MOST[at].store(most, Relaxed);
    Some([places::<0> as *const () as usize, places::<1> as *const () as usize][at])
}

/// `(in use, places)` of the pool whose address stands at `at`; `None` before the
/// title made it.
///
/// # Safety
/// `at` is 0 or a mapped place of the title's for a pool that stays once made.
unsafe fn used(at: usize) -> Option<(u32, u32)> {
    if at == 0 {
        return None;
    }
    // SAFETY: by contract.
    unsafe {
        let pool = (*(at as *const AtomicUsize)).load(Relaxed);
        let field = |field: usize| (*((pool + field) as *const AtomicU32)).load(Relaxed);
        (pool != 0).then(|| (field(USED), field(COUNT)))
    }
}

/// The frame boundary's call.
pub fn look() {
    for (at, most) in AT.iter().zip(&MOST) {
        // SAFETY: as in [`line`].
        if let Some((now, _)) = unsafe { used(at.load(Relaxed)) } {
            most.fetch_max(now, Relaxed);
        }
    }
}

/// The line for the log, asked for every minute.
pub fn line() -> Option<String> {
    let each: Vec<String> = (0..ALL)
        .filter_map(|i| {
            // SAFETY: the title's own places, set at the start.
            let (now, of) = unsafe { used(AT[i].load(Relaxed)) }?;
            let most = MOST[i].fetch_max(now, Relaxed).max(now);
            Some(format!("{} {now} of {of} in use, at most {most}", ROWS[i].1))
        })
        .collect();
    (!each.is_empty()).then(|| format!("title pools: {}", each.join("; ")))
}

#[cfg(test)]
mod tests {
    #[test]
    fn tern_a_job_pool_gets_more_places_and_never_fewer() {
        assert_eq!(super::room(448, 2000), 1792);
        assert_eq!(super::room(900, 2000), 2000, "a queue holds 2,048");
        assert_eq!(super::room(3000, 2000), 3000);
        assert_eq!(super::room(0, 2000), 0);
        assert_eq!(super::room(u32::MAX, 2000), u32::MAX);
    }

    #[test]
    fn tern_the_places_in_use_are_read_from_the_pool() {
        let pool = [0u32, 0, 0x730, 3000, 1234, 0];
        let mut address = 0usize;
        // SAFETY: the variable above stands for the title's place.
        let used = |address: &usize| unsafe { super::used(std::ptr::from_ref(address) as usize) };
        assert_eq!(used(&address), None);
        address = pool.as_ptr() as usize;
        assert_eq!(used(&address), Some((1234, 3000)));
        // SAFETY: no place at all.
        assert_eq!(unsafe { super::used(0) }, None);
    }
}
