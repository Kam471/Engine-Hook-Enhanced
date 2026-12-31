//! Texture levels no store has, read from the game's own files by threads of
//! ours.
//!
//! The title's streaming asks for them under its drain lock, on a thread its
//! frames wait for. There only the texture is booked and the reads are named
//! ([`super::load`]); inflating, detiling and the upload happen here, on
//! [`workers`] threads. Meanwhile the levels are [expected] in the texture: no
//! view names them, the slot shows the levels it had, and the status of the
//! batch that asked waits for the ticket on the queue's own worker
//! (`Command::Coming`).
//!
//! - **Order**: jobs start in the order they were asked for. Only a copy waits,
//!   for tickets made before its own, so the oldest job that runs never waits
//!   for one that was not started.
//! - **A texture released meanwhile**: its key answers stale; the job ends with
//!   nothing to wait for. A release racing the upload is the book's to order.
//! - **Failure**: any other refusal stops by name, as it did on the title's
//!   thread.
//!
//! [expected]: enginehook_d3d12::texture::Resident::expect

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};

use enginehook_contract::proof::Proof;
use enginehook_contract::refusal::{Refusal, Value};
use enginehook_core::resources::{Key, RETIRING, STALE_KEY};
use enginehook_d3d12::resource::HostResource;
use enginehook_d3d12::texture::Ticket;
use enginehook_d3d12::workers::{Work, place_current};

use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};

use super::engine::{DEVICE_MISSING, SLOT_MISMATCH, refuse};
use super::residency::{self, Current, tail_mask};
use crate::device::{self, DeviceOwner};

const SPAWN: Refusal = Refusal::new("revamped-cold-texture-thread");

/// The kept levels `keep..mips` of `from`, copied into the texture `to` whose
/// chain starts at `top`.
#[derive(Clone, Copy)]
pub(super) struct Copied {
    pub(super) from: Current,
    pub(super) to: Key,
    pub(super) top: u32,
    pub(super) keep: u32,
    pub(super) mips: u32,
}

enum Task {
    Fill(Box<super::load::Fill>),
    Copy(Copied, Vec<Arc<Ticket>>),
}

struct Job {
    key: Key,
    ticket: Arc<Ticket>,
    task: Task,
}

#[derive(Default)]
struct Pool {
    jobs: Mutex<VecDeque<Job>>,
    news: Condvar,
}

/// Threads for this: a quarter of the processors, two to four. The inflating
/// itself also has the decode pool.
fn workers() -> usize {
    std::thread::available_parallelism().map_or(2, |n| (n.get() / 4).clamp(2, 4))
}

fn pool() -> Result<&'static Pool, Refusal> {
    static POOL: OnceLock<Option<Arc<Pool>>> = OnceLock::new();
    let made = POOL.get_or_init(|| {
        let pool = Arc::new(Pool::default());
        let mut started = 0;
        for index in 0..workers() {
            let own = Arc::clone(&pool);
            let thread = std::thread::Builder::new().name(format!("revamped-cold-{index}")).spawn(move || {
                place_current(Work::Waited);
                // The frame's threads go first.
                // SAFETY: the calling thread's own pseudo handle.
                unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
                loop {
                    let job = {
                        let mut jobs = own.jobs.lock().unwrap_or_else(PoisonError::into_inner);
                        loop {
                            match jobs.pop_front() {
                                Some(job) => break job,
                                None => jobs = own.news.wait(jobs).unwrap_or_else(PoisonError::into_inner),
                            }
                        }
                    };
                    job.run();
                }
            });
            started += usize::from(thread.is_ok());
        }
        (started != 0).then_some(pool)
    });
    made.as_deref().ok_or(SPAWN)
}

/// Marks `mask` of `key` as on its way and hands the work over.
fn post(owner: &DeviceOwner, key: Key, mask: u32, task: Task) -> Result<(), Refusal> {
    let pool = pool()?;
    let ticket = Arc::new(Ticket::default());
    owner.book().with(key, |host, _| match host {
        HostResource::Texture(t) => {
            t.resident().expect(mask, Arc::clone(&ticket));
            Ok(())
        }
        _ => Err(SLOT_MISMATCH),
    })??;
    pool.jobs.lock().unwrap_or_else(PoisonError::into_inner).push_back(Job { key, ticket, task });
    pool.news.notify_one();
    Ok(())
}

/// Has the levels `mask` of the texture `fill` names read and uploaded.
pub(super) fn fill(owner: &DeviceOwner, key: Key, mask: u32, fill: super::load::Fill) -> Result<(), Refusal> {
    post(owner, key, mask, Task::Fill(Box::new(fill)))
}

/// Has the levels copied once every ticket of `after` ended.
pub(super) fn copy(owner: &DeviceOwner, copied: Copied, after: Vec<Arc<Ticket>>) -> Result<(), Refusal> {
    post(owner, copied.to, tail_mask(copied.keep, copied.mips), Task::Copy(copied, after))
}

impl Job {
    fn run(self) {
        let Job { key, ticket, task } = self;
        let made = device::owner().ok_or(DEVICE_MISSING).and_then(|owner| {
            let proof = match task {
                Task::Fill(fill) => fill.run(owner)?,
                Task::Copy(c, after) => {
                    for ticket in after {
                        ticket.wait();
                    }
                    residency::retain(owner, c.from, c.to, c.top, c.keep, c.mips)?;
                    owner.book().with(key, |host, _| match host {
                        HostResource::Texture(t) => t.resident().standing(tail_mask(c.keep, c.mips)).map(|s| s.proof).ok_or(residency::COPY),
                        _ => Err(SLOT_MISMATCH),
                    })??
                }
            };
            owner.book().with(key, |host, _| {
                if let HostResource::Texture(t) = host {
                    t.resident().arrive(&ticket);
                }
            })?;
            Ok(proof)
        });
        match made {
            Ok(proof) => ticket.end(proof),
            // The title let go of the texture: nobody waits for its levels.
            Err(why) if why == STALE_KEY || why == RETIRING => ticket.end(Proof::NONE),
            Err(why) => refuse(why, &[("work", Value::Name("a texture read from the game's own file"))]),
        }
    }
}
