//! One number per frame, for Streamline: Reflex, DLSS and frame generation name
//! a frame by it.
//!
//! The title marks the moments of its frames itself, each with the frame's own
//! id (`frame/marks`): the simulation begins (just before the input is read) and
//! ends, the render thread begins to draw it, and `PresentX` is called for it on
//! the thread that feeds the queues. A number is given at the first of them and
//! found again by the id at the others. A frame the render thread draws without
//! a tick, or draws again, gets a number of its own there.
//!
//! The upscale request of a frame comes between the third and the fourth
//! ([`drawing`]), its present after the fourth ([`presenting`]).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use super::{REFLEX, abi, tell_reflex, token};

enginehook_telemetry::counters! {
    // Frames held by Reflex before their input was read, timed.
    pub REFLEX_SLEEPS = "streamline/reflex-sleeps";
    // Presents of a frame that the title never marked as begun.
    pub WITHOUT_TICK = "streamline/presents-without-tick";
}

/// The title's own mark of no frame.
const NONE: u64 = u64::MAX;
/// More frames than these are never under way.
const KEPT: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Frame {
    id: u64,
    number: u64,
    drawn: bool,
    presented: bool,
}

/// The frames under way, oldest first. Pure.
#[derive(Debug, Default)]
struct Row {
    last: u64,
    frames: VecDeque<Frame>,
}

impl Row {
    const fn new() -> Row {
        Row { last: 0, frames: VecDeque::new() }
    }

    fn next(&mut self) -> u64 {
        self.last += 1;
        self.last
    }

    fn push(&mut self, id: u64, drawn: bool) -> u64 {
        let number = self.next();
        if self.frames.len() >= KEPT {
            self.frames.pop_front();
        }
        self.frames.push_back(Frame { id, number, drawn, presented: false });
        number
    }

    fn begins(&mut self, id: u64) -> u64 {
        self.push(id, false)
    }

    fn of(&self, id: u64) -> Option<u64> {
        self.frames.iter().rev().find(|f| f.id == id).map(|f| f.number)
    }

    fn draws(&mut self, id: u64) -> u64 {
        match self.frames.iter_mut().find(|f| f.id == id && !f.drawn) {
            Some(frame) => {
                frame.drawn = true;
                frame.number
            }
            None => self.push(id, true),
        }
    }

    fn presents(&mut self, id: u64) -> Option<u64> {
        let frame = self.frames.iter_mut().find(|f| f.id == id && f.drawn && !f.presented)?;
        frame.presented = true;
        Some(frame.number)
    }
}

static ROW: Mutex<Row> = Mutex::new(Row::new());
static DRAWING: AtomicU64 = AtomicU64::new(0);
static PRESENTING: AtomicU64 = AtomicU64::new(0);

fn row<R>(f: impl FnOnce(&mut Row) -> R) -> R {
    f(&mut ROW.lock().unwrap_or_else(PoisonError::into_inner))
}

fn on() -> bool {
    REFLEX.get().is_some()
}

/// A latency marker for the frame `number`.
pub(super) fn mark(kind: u32, number: u64) {
    super::adaptive::stage(number,kind);
    if kind <= 5 { trace_stage(number,kind as usize); }
    if let (Some(reflex), Some(token)) = (REFLEX.get(), token(number)) {
        // SAFETY: thread-safe (`sl_pcl.h`) for a live frame token.
        unsafe { (reflex.marker)(kind, token) };
    }
}

/// The title's frame `id` begins and reads its input next, on the update
/// thread: Reflex holds it here until the card can soon take it.
pub fn begins(id: u64) {
    if id == NONE || !on() {
        return;
    }
    tell_reflex();
    let number = row(|row| row.begins(id));
    trace_stage(number,6);
    // Optional 2x-only experiment. Keep the Streamline mode, latency markers,
    // game cap, and the queue's existing fence/back-pressure unchanged.
    static HOST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let host = *HOST.get_or_init(|| std::env::var("EH_HOST_PACING").as_deref()==Ok("1"))
        && super::wanted()==1 && super::generation::pacing_ready();
    if host {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| tracing::info!("pacing test: 2x host timing, driver sleep skipped, Reflex markers retained"));
    }
    if !host && !super::adaptive::before_input(number) && super::reflex_mode() != 0
        && crate::present::pacer::in_play()
        && may_hold()
        && let (Some(reflex), Some(token)) = (REFLEX.get(), token(number))
    {
        enginehook_telemetry::timed!(REFLEX_SLEEPS);
        let since = Instant::now();
        // SAFETY: a live frame token.
        unsafe { (reflex.sleep)(token) };
        let us = since.elapsed().as_micros() as u64;
        super::holds::held(us);
        crate::present::record::held(us);
    }
    mark(abi::SIMULATION_START, number);
}

/// Whether Reflex may hold this frame ([`super::holds`]); the driver hears of a
/// change at once.
fn may_hold() -> bool {
    // (Frames are generated only with it.)
    if super::wanted() > 0 {
        super::holds::count(true);
        return true;
    }
    let holds = super::holds::frame(crate::present::late::gpu_was_behind());
    tell_reflex();
    holds
}

/// Its simulation is over.
pub fn simulated(id: u64) {
    if on() && let Some(number) = row(|row| row.of(id)) {
        mark(abi::SIMULATION_END, number);
    }
}

/// The render thread begins to draw it.
pub fn draws(id: u64) {
    if id == NONE || !on() {
        return;
    }
    let number = row(|row| row.draws(id));
    DRAWING.store(number, Relaxed);
    mark(abi::RENDER_SUBMIT_START, number);
}

/// `PresentX` is called for it next, on this thread.
pub fn presents(id: u64) {
    if on() {
        let n = row(|row| row.presents(id)).unwrap_or(0);
        trace_stage(n,7);
        PRESENTING.store(n, Relaxed);
    }
}

/// The number for the upscale request being made now: that of the frame being
/// drawn, each number once.
pub fn drawing() -> u64 {
    match DRAWING.swap(0, Relaxed) {
        0 => row(Row::next),
        number => number,
    }
}

/// The number of the frame about to be presented; 0: Streamline is not there.
pub(crate) fn presenting() -> u64 {
    if !on() {
        return 0;
    }
    match PRESENTING.swap(0, Relaxed) {
        0 => {
            enginehook_telemetry::count!(WITHOUT_TICK);
            row(Row::next)
        }
        number => number,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_keeps_its_number_from_its_input_to_its_present() {
        let mut row = Row::new();
        let (a, b) = (row.begins(100), row.begins(101));
        assert_eq!((a, b), (1, 2));
        assert_eq!(row.of(100), Some(1));
        // The render thread is a frame behind the simulation, the present another.
        assert_eq!(row.draws(100), a);
        assert_eq!(row.begins(102), 3);
        assert_eq!(row.draws(101), b);
        assert_eq!((row.presents(100), row.presents(101)), (Some(a), Some(b)));
        assert_eq!(row.presents(101), None, "shown once under its number");
        assert_eq!(row.presents(102), None, "not drawn yet");
    }

    #[test]
    fn a_frame_drawn_without_a_tick_or_again_has_a_number_of_its_own() {
        let mut row = Row::new();
        assert_eq!(row.draws(7), 1, "no simulation of it was seen");
        assert_eq!(row.presents(7), Some(1));
        let ticked = row.begins(8);
        assert_eq!(row.draws(8), ticked);
        let again = row.draws(8);
        assert_eq!(again, ticked + 1);
        assert_eq!((row.presents(8), row.presents(8)), (Some(ticked), Some(again)), "in the order they were drawn");
    }

    #[test]
    fn frames_that_never_came_to_a_present_are_forgotten() {
        let mut row = Row::new();
        for id in 0..100 {
            row.begins(id);
        }
        assert_eq!(row.frames.len(), KEPT);
        assert_eq!((row.of(50), row.of(99)), (None, Some(100)));
    }
}

// Observe existing markers only. Samples come from multiple threads and
// describe overlapping work, so these intervals are not additive CPU costs.
pub(crate) fn trace_stage(n:u64,k:usize) {
    use std::sync::OnceLock;
    static ACTIVE: OnceLock<bool> = OnceLock::new();
    if n==0 || !*ACTIVE.get_or_init(|| std::env::var("EH_PHASES").as_deref()==Ok("1")) {return;}
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    static ROWS: [[AtomicU64;11];128] = [const { [const { AtomicU64::new(0) };11] };128];
    let t=EPOCH.get_or_init(Instant::now).elapsed().as_micros() as u64;
    let row = &ROWS[n as usize%128];
    row[k].store(t,Relaxed);
    if k==5 {
        let mut times = [0u64;11];
        for i in 0..11 { times[i]=row[i].swap(0,Relaxed); }
        tracing::info!(frame=n, ?times, "pacing test: stages");
    }
}
