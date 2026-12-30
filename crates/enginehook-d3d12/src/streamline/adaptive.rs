//! Experimental per-game-frame pacing for the unmodified NVIDIA 2x path.
//! Inspired by Tequila Native's tick hold and Beer's predictive lead.
//! All times in microseconds on one monotonic clock. No swap-chain waitable,
//! global driver override, additional graphics submission or input-thread fence wait.
use crate::fence::FenceTimeline;
use std::sync::{
    Arc, Mutex, OnceLock, PoisonError,
    atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
    mpsc::{SyncSender, sync_channel},
};
use std::time::{Duration, Instant};

const WINDOW: usize = 24;
const STALE: u64 = 200_000;
const DEPTH: usize = 16;
static NATIVE: AtomicBool = AtomicBool::new(false);
static HEALTH: AtomicU32 = AtomicU32::new(0);
static ACCEPTED: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct Options {
    active: bool,
    observe: bool,
    lead: u64,
    max_wait: u64,
    trace: bool,
}
fn options() -> &'static Options {
    static OPT: OnceLock<Options> = OnceLock::new();
    OPT.get_or_init(|| {
        let mode = std::env::var("EH_ADAPTIVE_2X").unwrap_or_default();
        let us = |name: &str, def: u64, hi: u64| {
            std::env::var(name)
                .ok()
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(def)
                .clamp(500, hi)
        };
        let opt = Options {
            active: mode == "1",
            observe: mode == "1" || mode == "observe",
            lead: us("EH_LEAD_US", 2000, 8000),
            max_wait: us("EH_HOLD_US", 4000, 8000),
            trace: std::env::var("EH_PHASES").as_deref() == Ok("1"),
        };
        if opt.observe {
            tracing::info!(
                active = opt.active,
                lead_us = opt.lead,
                max_us = opt.max_wait,
                "adaptive: clock enabled"
            );
        }
        opt
    })
}
pub(super) fn native(ok: bool) {
    NATIVE.store(ok, Relaxed);
}
pub(super) fn accepted(ok: bool) {
    ACCEPTED.store(ok, Relaxed);
}
pub(super) fn healthy(ok: bool) {
    if ok {
        let _ = HEALTH.try_update(Relaxed, Relaxed, |n| Some(n.saturating_add(1).min(16)));
    } else {
        HEALTH.store(0, Relaxed);
    }
}
fn now() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_micros() as u64 + 1
}
#[derive(Default, Clone, Copy)]
struct Stamp {
    id: u64,
    start: u64,
    draw: u64,
    send: u64,
}
#[derive(Default)]
struct Model {
    slots: [Stamp; DEPTH],
    periods: [u64; WINDOW],
    cpu: [u64; WINDOW],
    count: usize,
    last_id: u64,
    done: u64,
    returned: u64,
    last_start: u64,
    cooldown: u32,
    slow: u32,
    expiries: u32,
    calls: u32,
    host: u32,
    held: u32,
    total_us: u64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Plan {
    Driver,
    Host(u64),
}
fn robust(mut a: [u64; WINDOW], q: usize) -> u64 {
    a.sort_unstable();
    let n = a.iter().take_while(|v| **v == 0).count();
    if n == WINDOW {
        0
    } else {
        a[n + (WINDOW - n - 1) * q / 100]
    }
}
impl Model {
    fn reset_samples(&mut self) {
        self.count = 0;
        self.periods.fill(0);
        self.cpu.fill(0);
        self.last_id = 0;
        self.done = 0;
        self.slow = 0;
    }
    fn finish(&mut self, id: u64, t: u64) {
        let f = self.slots[id as usize % DEPTH];
        if f.id != id
            || f.start == 0
            || f.draw < f.start
            || f.send < f.draw
            || t < f.send
            || id <= self.last_id
        {
            return;
        }
        let step = t.saturating_sub(self.done);
        if id != self.last_id + 1 || self.done == 0 || step > STALE {
            self.reset_samples();
        } else if (5_000..=60_000).contains(&step) && f.draw - f.start < 60_000 {
            let pos = self.count % WINDOW;
            self.periods[pos] = step;
            self.cpu[pos] = f.draw - f.start;
            self.count += 1;
        }
        if step > 56_000 && self.done != 0 {
            self.slow += 1;
        } else {
            self.slow = self.slow.saturating_sub(1);
        }
        if self.slow >= 6 {
            self.cooldown = 120;
            self.reset_samples();
        }
        self.done = t;
        self.last_id = id;
    }
    fn plan(&mut self, id: u64, t: u64, opt: &Options) -> Plan {
        if self.cooldown != 0 {
            self.cooldown -= 1;
            return Plan::Driver;
        }
        if self.done == 0
            || t.saturating_sub(self.done) > STALE
            || id <= self.last_id
            || id - self.last_id > 5
        {
            if self.count != 0 {
                self.expiries += 1;
                self.reset_samples();
            }
            return Plan::Driver;
        }
        if self.count < 12 || self.last_start == 0 {
            return Plan::Driver;
        }
        let period = robust(self.periods, 50);
        let before = id - self.last_id - 1;
        // No spare GPU work, or no overlap with a second pending Present. Do not
        // add a delay just to make a frame-time graph look regular.
        if before == 0
            || id.saturating_sub(self.returned) <= 2
            || !(6_000..=45_000).contains(&period)
        {
            return Plan::Host(0);
        }
        // Predict the prior frame's GPU-copy completion. The render-start marker is
        // an estimate of when the CPU can begin submitting. Exclude the longest
        // CPU tails, and don't learn a full extra frame of queue blocking as work.
        let need = robust(self.cpu, 85).min(period * 3 / 4) + opt.lead;
        let due = (self.done + before * period).saturating_sub(need);
        // Never compound a slow game tick. Limit the *change* in the interval
        // and the total hold. Re-estimate after each completed GPU copy.
        let deadline = due.min(self.last_start + period + 900);
        let wait = deadline.saturating_sub(t).min(opt.max_wait);
        Plan::Host(if wait < 250 { 0 } else { wait })
    }
}
fn lock() -> std::sync::MutexGuard<'static, Model> {
    static M: OnceLock<Mutex<Model>> = OnceLock::new();
    M.get_or_init(Default::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}
struct Sample {
    id: u64,
    value: u64,
    clock: Arc<dyn FenceTimeline>,
}
// Bounded queue. A stalled observer drops telemetry, never stalls a producer.
pub(crate) fn submitted(id: u64, clock: &Arc<dyn FenceTimeline>, value: u64) {
    if !options().observe || id == 0 || value == 0 {
        return;
    }
    {
        let mut m = lock();
        let f = &mut m.slots[id as usize % DEPTH];
        if f.id != id {
            return;
        }
        f.send = now();
    }
    static TX: OnceLock<Option<SyncSender<Sample>>> = OnceLock::new();
    let tx = TX.get_or_init(|| {
        let (tx, rx) = sync_channel::<Sample>(6);
        std::thread::Builder::new()
            .name("pacing-fence".into())
            .spawn(move || {
                while let Ok(sample) = rx.recv() {
                    if sample.clock.wait_for(sample.value, 120).is_ok() {
                        let t = now();
                        let mut m = lock();
                        m.finish(sample.id, t);
                        if options().trace {
                            let f = m.slots[sample.id as usize % DEPTH];
                            drop(m);
                            tracing::info!(
                                id = sample.id,
                                begin = f.start,
                                draw = f.draw,
                                send = f.send,
                                done = t,
                                "adaptive: fence"
                            );
                        }
                    }
                }
            })
            .ok()
            .map(|_| tx)
    });
    if let Some(tx) = tx {
        let _ = tx.try_send(Sample {
            id,
            value,
            clock: Arc::clone(clock),
        });
    }
}
pub(super) fn before_input(id: u64) -> bool {
    let o = options();
    if !o.active {
        return false;
    }
    if !NATIVE.load(Relaxed)
        || !ACCEPTED.load(Relaxed)
        || HEALTH.load(Relaxed) < 8
        || !super::generation::pacing_ready()
        || super::wanted() != 1
        || super::reflex_mode() != 1
        || !crate::present::pacer::in_play()
        || crate::present::pacer::cap_period_ns().is_some()
    {
        return false;
    }
    let t = now();
    let mut m = lock();
    let plan = m.plan(id, t, o);
    m.calls += 1;
    if let Plan::Host(us) = plan {
        m.host += 1;
        m.held += u32::from(us != 0);
        m.total_us += us;
    }
    if m.calls == 240 {
        let (host, held, delay, period, expiry) = (
            m.host,
            m.held,
            m.total_us,
            robust(m.periods, 50),
            m.expiries,
        );
        m.host = 0;
        m.held = 0;
        m.total_us = 0;
        m.calls = 0;
        drop(m);
        tracing::info!(
            host,
            held,
            delay,
            period,
            expiry,
            "adaptive: last 240 eligible ticks"
        );
    } else {
        drop(m);
    }
    match plan {
        Plan::Driver => false,
        Plan::Host(us) => {
            let left = (t + us).saturating_sub(now());
            if left > 150 {
                std::thread::sleep(Duration::from_micros(left));
            }
            true
        }
    }
}
pub(super) fn stage(id: u64, kind: u32) {
    if !options().observe || id == 0 {
        return;
    }
    let t = now();
    let mut m = lock();
    let pos = id as usize % DEPTH;
    if kind == super::abi::SIMULATION_START {
        m.slots[pos] = Stamp {
            id,
            start: t,
            ..Stamp::default()
        };
        m.last_start = t;
    } else if kind == super::abi::RENDER_SUBMIT_START && m.slots[pos].id == id {
        m.slots[pos].draw = t;
    } else if kind == super::abi::PRESENT_END {
        m.returned = m.returned.max(id);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn settings() -> Options {
        Options {
            active: true,
            observe: true,
            lead: 2000,
            max_wait: 4000,
            trace: false,
        }
    }
    fn warm() -> Model {
        Model {
            count: 24,
            periods: [23000; 24],
            cpu: [16000; 24],
            last_start: 99000,
            done: 100000,
            last_id: 8,
            returned: 8,
            ..Model::default()
        }
    }
    #[test]
    fn bounded_backlog() {
        let mut m = warm();
        assert_eq!(m.plan(11, 115000, &settings()), Plan::Host(4000));
        assert_eq!(m.plan(11, 122800, &settings()), Plan::Host(0));
    }
    #[test]
    fn stale_returns_driver() {
        let mut m = warm();
        assert_eq!(m.plan(11, 340000, &settings()), Plan::Driver);
        assert_eq!(m.count, 0);
    }
    #[test]
    fn one_prior_present_runs_free() {
        let mut m = warm();
        m.returned = 9;
        assert_eq!(m.plan(11, 115000, &settings()), Plan::Host(0));
    }
    #[test]
    fn bad_clock_or_gaps() {
        let mut m = warm();
        assert_eq!(m.plan(18, 121000, &settings()), Plan::Driver);
        assert_eq!(Model::default().plan(2, 4000, &settings()), Plan::Driver);
    }
    #[test]
    fn queue_empty_no_hold() {
        let mut m = warm();
        m.returned = 6;
        assert_eq!(m.plan(9, 115000, &settings()), Plan::Host(0));
    }
    #[test]
    fn ignores_outlier() {
        let mut m = warm();
        m.periods[0] = 56000;
        m.cpu[0] = 49000;
        assert_eq!(m.plan(11, 121000, &settings()), Plan::Host(1900));
    }
    #[test]
    fn repeated_slow_frames_hand_back() {
        let mut m = warm();
        for n in 9..15 {
            let t = m.done + 59000;
            m.slots[n % DEPTH] = Stamp {
                id: n as u64,
                start: t - 42000,
                draw: t - 22000,
                send: t - 2000,
            };
            m.finish(n as u64, t);
        }
        assert!(m.cooldown > 0);
        assert_eq!(m.plan(16, m.done + 500, &settings()), Plan::Driver);
    }
}
