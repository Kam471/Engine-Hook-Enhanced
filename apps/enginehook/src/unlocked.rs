//! The achievements of this PC for the F10 menu, and the day of an unlock as the
//! menu and the launcher show it.

use enginehook_settings::achievements::{Standing, Standings};

/// Those the running title reported so far; `None`: they are not kept in this
/// run, and the log says why.
pub fn standings() -> Option<Standings> {
    let entries = enginehook_hle::modules::achievements::entries()?;
    Some(entries.into_iter().map(|(id, p)| (id, Standing { percent: p.percent, unlocked: p.unlocked.map(day), found: p.found })).collect())
}

pub fn day(unix: u64) -> String {
    let stamp = enginehook_saves::copies::stamp(local(unix));
    format!("{}-{}-{}", &stamp[..4], &stamp[4..6], &stamp[6..8])
}

/// The seconds a clock on the wall shows at `unix`; `unix` itself where
/// Windows cannot say.
fn local(unix: u64) -> u64 {
    use windows_sys::Win32::Foundation::FILETIME;
    /// Seconds from 1601 to 1970, and the units of a FILETIME in one.
    const TO_1970: u64 = 11_644_473_600;
    const UNITS: u64 = 10_000_000;
    let Some(utc) = unix.checked_add(TO_1970).and_then(|s| s.checked_mul(UNITS)) else { return unix };
    let (utc, mut here) = (FILETIME { dwLowDateTime: utc as u32, dwHighDateTime: (utc >> 32) as u32 }, FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 });
    // SAFETY: two values of this frame.
    if unsafe { windows_sys::Win32::Storage::FileSystem::FileTimeToLocalFileTime(&utc, &mut here) } == 0 {
        return unix;
    }
    ((u64::from(here.dwHighDateTime) << 32 | u64::from(here.dwLowDateTime)) / UNITS).saturating_sub(TO_1970)
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_day_is_the_clocks_and_no_time_stops_the_page() {
        // Noon UTC is the same day from -11 to +11 hours.
        assert_eq!(super::day(1_798_632_000), "2026-12-30");
        assert_eq!(super::local(u64::MAX), u64::MAX);
    }
}
