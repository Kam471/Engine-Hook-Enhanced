//! The timer's clock: the TSC on x86-64 (a few cycles, no syscall), converted
//! to time on the reporter thread from the measured TSC rate.

#[cfg(target_arch = "x86_64")]
#[inline(always)]
pub fn ticks() -> u64 {
    // SAFETY: `rdtsc` has no preconditions on x86-64.
    unsafe { core::arch::x86_64::_rdtsc() }
}

#[cfg(not(target_arch = "x86_64"))]
#[inline(always)]
pub fn ticks() -> u64 {
    use std::sync::OnceLock;
    use std::time::Instant;
    static BASE: OnceLock<Instant> = OnceLock::new();
    BASE.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

/// The ticks from `from` to `to`; 0 when the clock of the processor that read
/// `to` is behind the other's.
#[inline(always)]
pub fn elapsed(from: u64, to: u64) -> u64 {
    to.saturating_sub(from)
}

/// The system's performance counter in nanoseconds: the clock a queue's
/// calibration puts GPU timestamps on. `None` where there is none.
pub fn counter_ns() -> Option<u64> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
        let (mut now, mut rate) = (0i64, 0i64);
        // SAFETY: live out pointers; neither call can fail.
        unsafe {
            QueryPerformanceCounter(&mut now);
            QueryPerformanceFrequency(&mut rate);
        }
        let ns = (rate > 0).then(|| i128::from(now) * 1_000_000_000 / i128::from(rate))?;
        u64::try_from(ns).ok()
    }
    #[cfg(not(windows))]
    None
}

/// Ticks per nanosecond between two (instant, ticks) readings.
pub fn rate(from: (std::time::Instant, u64), to: (std::time::Instant, u64)) -> f64 {
    let ns = to.0.duration_since(from.0).as_nanos() as f64;
    let t = elapsed(from.1, to.1) as f64;
    if ns > 0.0 && t > 0.0 { t / ns } else { 1.0 }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_clock_that_is_behind_gives_no_time() {
        assert_eq!(super::elapsed(100, 130), 30);
        assert_eq!(super::elapsed(130, 100), 0);
    }
}
