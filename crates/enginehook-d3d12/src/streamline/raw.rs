//! Frame-level interlock between the title reflection options and DLSSD.
//! Only arm on a streak of actual successful evaluations with valid guides.
//! Settings are immutable for the process. An evaluation failure or a skipped
//! frame withdraws the permission before the next recording.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::*};

static WANTED: AtomicBool = AtomicBool::new(false);
static SWITCH: OnceLock<fn(bool)> = OnceLock::new();
static ACTIVE: AtomicU64 = AtomicU64::new(0);
static READY: AtomicU64 = AtomicU64::new(0);
static LAST: AtomicU64 = AtomicU64::new(0);
static COUNT: AtomicU64 = AtomicU64::new(0);
static LAST_RAW: AtomicU64 = AtomicU64::new(0);
static CHANGE: AtomicBool = AtomicBool::new(false);
const SETTLE: u64 = 8;

// The DLSS token is consumed once when the upscale request is recorded.
// A second command-list worker may still be recording this frame's earlier
// opaque pass. Keep only its number until PresentX, never the token or views.
// A new draw, unknown present, or a failed RR evaluation invalidates the slot.
#[derive(Default)]
struct OpaqueFrame(AtomicU64);
impl OpaqueFrame {
    fn start(&self, n: u64) {
        self.0.store(n, Release);
    }
    fn read(&self) -> u64 {
        self.0.load(Acquire)
    }
    fn close(&self, n: u64) {
        if n == 0 {
            self.start(0);
        } else {
            let _ = self.0.compare_exchange(n, 0, AcqRel, Acquire);
        }
    }
}
static RECORDING: OpaqueFrame = OpaqueFrame(AtomicU64::new(0));
pub(crate) fn opaque_frame() -> u64 {
    RECORDING.read()
}
pub(super) fn finish_opaque(n: u64) {
    RECORDING.close(n);
}

pub fn request_raw(on: bool) {
    WANTED.store(on, Release);
    tracing::info!(requested = on, "Beer raw: startup preference");
}
pub fn raw_wanted() -> bool {
    WANTED.load(Acquire)
}
pub fn set_raw_switch(switch: fn(bool)) -> bool {
    SWITCH.set(switch).is_ok()
}
fn eligible(streak: u64, last: u64, frame: u64, rr: bool) -> bool {
    rr && streak >= SETTLE && frame > 0 && last != 0 && last < frame && frame - last <= 2
}
pub(super) fn begin(frame: u64) {
    let Some(switch) = SWITCH.get() else { return };
    RECORDING.start(0);
    // No second use of a successful evaluation. The simulator can skip tick IDs.
    let ok = LAST.swap(0, AcqRel);
    let on = eligible(
        READY.load(Acquire),
        ok,
        frame,
        super::rr_ready() && raw_wanted(),
    );
    if ok == 0 {
        READY.store(0, Release);
    }
    let was = ACTIVE.swap(if on { frame } else { 0 }, AcqRel) != 0;
    if was != on {
        CHANGE.store(true, Release);
        tracing::info!(
            frame,
            enabled = on,
            "Beer raw: title reflection filters switched"
        );
    }
    switch(on);
    RECORDING.start(frame);
}
pub(super) fn switched() -> bool {
    CHANGE.swap(false, AcqRel)
}
pub(crate) fn selected(number: u64) -> bool {
    number != 0 && ACTIVE.load(Acquire) == number
}
pub(super) fn result(number: u64, success: bool) {
    if !raw_wanted() {
        return;
    }
    if !success {
        finish_opaque(number);
        READY.store(0, Release);
        LAST.store(0, Release);
        LAST_RAW.store(0, Release);
        return;
    }
    READY.fetch_add(1, AcqRel);
    LAST.store(number, Release);
    if selected(number) {
        let count = COUNT.fetch_add(1, Relaxed) + 1;
        LAST_RAW.store(number, Release);
        if count == 1 || count == 120 || count.is_multiple_of(120) {
            super::energy::report();
            tracing::info!(number, count, "Beer raw: filter bypass with RR E evaluated");
        }
    } else {
        LAST_RAW.store(0, Release);
    }
}
pub fn raw_status() -> &'static str {
    if !raw_wanted() {
        return "";
    }
    if SWITCH.get().is_none() {
        return " / Raw unavailable";
    }
    let last = LAST_RAW.load(Acquire);
    if last != 0 && ACTIVE.load(Acquire) != 0 {
        if super::energy::recorded(last) {
            return " / Raw opaque";
        }
        return " / Raw filters";
    }
    " / Raw waiting"
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opaque_scope_ends_on_present_loss_or_supersession() {
        let open = OpaqueFrame::default();
        assert_eq!(open.read(), 0);
        open.start(18);
        assert_eq!(open.read(), 18);
        open.start(19);
        open.close(18);
        assert_eq!(open.read(), 19);
        open.close(19);
        assert_eq!(open.read(), 0);
        open.start(22);
        open.close(0);
        assert_eq!(open.read(), 0);
    }
    #[test]
    fn raw_never_arms_on_a_stale_or_unverified_frame() {
        assert!(eligible(8, 21, 22, true));
        for (n, last, now, rr) in [
            (7, 21, 22, true),
            (9, 0, 23, true),
            (9, 22, 22, true),
            (9, 20, 24, true),
            (9, 20, 21, false),
        ] {
            assert!(!eligible(n, last, now, rr));
        }
    }
}
static RESOLVED: AtomicU64 = AtomicU64::new(0);
pub(crate) fn seen(code: u64, root: Option<u32>, indirect: bool) {
    let frame = opaque_frame();
    if frame == 0 {
        return;
    }
    let bit = match code {
        0x4031c6c05fa7ec48 => {
            if root.is_some() {
                RESOLVED.store(frame, Release);
            }
            1
        }
        0xfd8393c7f4e0e3da => 2,
        0x71883e40620a567a => 4,
        0x63381c3250b287fa => 8,
        0x441c0b3940ddfa2d => 16,
        0x1069ceb574bc92ca => 32,
        0xff6fdf23ce0b9048 => 64,
        0x03e3e26783a5799b => 128,
        _ => 256,
    };
    static SAW: AtomicU64 = AtomicU64::new(0);
    let key = if selected(frame) { bit << 16 } else { bit };
    if SAW.fetch_or(key, Relaxed) & key == 0 {
        tracing::info!(frame,raw=selected(frame),program=%format_args!("{code:016x}"),?root,indirect,"Beer raw: reflection pass");
    }
}
