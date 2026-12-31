//! RenoDX.4-style HDR grading for the HDR10 compose stage.
//!
//! The DRT math lives in `shaders/reno4.hlsli` (PhotopicDRT, MIT, by Musa
//! Haji; Tequila's adapter, GPL-3.0-or-later). This pass applies it to the
//! title's PQ-coded BT.2020 picture before the SDR interface is laid over it. The
//! title has tone mapped that picture already, so with every control neutral it
//! passes as it is; the controls below work from there.
//! It is a post-process adaptation of RenoDX.4's tone mapping; it does not
//! install Tequila's 160-program title shader hooks or LUT pack.
//!
//! The controls are the F10 menu's HDR tab, live ([`set_look`]). An environment
//! that names a tone mapper wins over it for the whole run:
//!
//! Env (all read once when the presenter starts):
//! - `ENGINEHOOK_HDR_TONEMAP` (fallback `LARP_HDR_TONEMAP`): `photopic`,
//!   `renodx`, `reno4`, `on` or `1` turns the pass on; unset, `off`,
//!   `hdr10` leave the title's HDR10 picture unchanged.
//! - `ENGINEHOOK_HDR_GAME_NITS`: how bright the picture is, default 203,
//!   clamped 48..500: as the title made it (does not change the SDR UI white).
//! - `ENGINEHOOK_HDR_PEAK_NITS`: tone-map peak in nits; unset or 0 uses the
//!   display's reported peak; clamped 48..10000.
//! - `ENGINEHOOK_HDR_EXPOSURE`: pre-tone-map linear exposure, default 1,
//!   clamped 0..4.
//! - `ENGINEHOOK_HDR_CONTRAST`, `ENGINEHOOK_HDR_SATURATION`,
//!   `ENGINEHOOK_HDR_HIGHLIGHTS`, `ENGINEHOOK_HDR_SHADOWS`: multipliers on
//!   the neutral settings, default 1 (clamped 0.1..3, 0..2, 0.05..2,
//!   0..2 respectively).
//! - `ENGINEHOOK_HDR_FLARE`, `ENGINEHOOK_HDR_BLOWOUT`,
//!   `ENGINEHOOK_HDR_ROLLOFF`: deep-black flare (default 0, 0..1.5),
//!   highlight blowout desaturation (default 0, 0..1), and shoulder
//!   highlight roll-off width (default 1.35, 0.25..2.5).
//! - `ENGINEHOOK_HDR_GAMUT`: `bt2020`/`auto` (default) or `p3`/`dci_p3`
//!   (compress to DCI-P3 inside the BT.2020 HDR10 container).

pub(super) const CONSTANTS: usize = 14;
const DEFAULT_GAME_NITS: f32 = 203.0;
const DEFAULT_PEAK_NITS: f32 = 1000.0;
const DEFAULT_ROLLOFF: f32 = 1.35;

/// The F10 rows' numbers, in the order of the settings' `HdrKnob`.
pub type HdrLook = [u16; 13];

/// Where they come from: asked once for every HDR present.
static LOOK: std::sync::OnceLock<fn() -> HdrLook> = std::sync::OnceLock::new();

/// Names who tells the F10 rows of the HDR tab; the first caller stays.
pub fn set_look(look: fn() -> HdrLook) {
    let _ = LOOK.set(look);
}

/// Resolved values for the compose shader's HDR10 cbuffer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::present) struct HdrGrade {
    pub(super) active: bool,
    pub(super) game_nits: f32,
    pub(super) peak_nits: f32,
    pub(super) exposure: f32,
    pub(super) contrast: f32,
    pub(super) saturation: f32,
    pub(super) highlights: f32,
    pub(super) shadows: f32,
    pub(super) flare: f32,
    pub(super) blowout: f32,
    pub(super) rolloff: f32,
    pub(super) gamut: f32,
    /// The peak the title was told, which its own tone mapping ends at.
    pub(super) title_peak: f32,
}

impl Default for HdrGrade {
    fn default() -> Self {
        Self {
            active: false,
            game_nits: DEFAULT_GAME_NITS,
            peak_nits: DEFAULT_PEAK_NITS,
            exposure: 1.0,
            contrast: 1.0,
            saturation: 1.0,
            highlights: 1.0,
            shadows: 1.0,
            flare: 0.0,
            blowout: 0.0,
            rolloff: DEFAULT_ROLLOFF,
            gamut: 0.0,
            title_peak: DEFAULT_PEAK_NITS,
        }
    }
}

fn env_first(keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| std::env::var(key).ok())
}

fn enabled(raw: Option<&str>) -> bool {
    matches!(
        raw.map(|value| value.trim().to_ascii_lowercase()).as_deref(),
        Some("photopic" | "photopic_drt" | "renodx" | "reno4" | "on" | "1" | "true" | "yes" | "2")
    )
}

fn number(raw: Option<&str>, fallback: f32) -> f32 {
    raw.and_then(|text| text.trim().parse::<f32>().ok())
        .filter(|value| value.is_finite())
        .unwrap_or(fallback)
}

fn clamped(raw: Option<&str>, fallback: f32, low: f32, high: f32) -> f32 {
    number(raw, fallback).clamp(low, high)
}

impl HdrGrade {
    /// Resolves the grade from the process environment. `display_peak_nits`
    /// is the screen's reported peak; non-positive or non-finite values fall
    /// back to 1000 nits.
    ///
    /// `None` when the environment does not name a tone mapper: the F10 rows
    /// count then ([`HdrGrade::live`]).
    pub(in crate::present) fn from_env(display_peak_nits: f32) -> Option<Self> {
        let raw = env_first(&["ENGINEHOOK_HDR_TONEMAP", "LARP_HDR_TONEMAP"])?;
        Some(Self::resolve(Some(&raw), |key| std::env::var(key).ok(), display_peak_nits))
    }

    /// The grade of the F10 rows now, and the SDR white they ask for (`None`:
    /// Windows' own).
    pub(super) fn live(display_peak_nits: f32) -> (Self, Option<f32>) {
        LOOK.get().map_or_else(|| (Self::default(), None), |look| Self::of_look(&look(), display_peak_nits))
    }

    /// `look` in the order of the settings' `HdrKnob`: mapper, peak, game white,
    /// interface white, gamut, then percentages.
    fn of_look(look: &HdrLook, display_peak_nits: f32) -> (Self, Option<f32>) {
        let [mapper, peak, game, ui, gamut, exposure, highlights, shadows, contrast, saturation, blowout, flare, rolloff] = look.map(f32::from);
        let white = (ui > 0.0).then_some(ui);
        if mapper < 0.5 {
            return (Self::default(), white);
        }
        let reported = if display_peak_nits.is_finite() && display_peak_nits > 0.0 { display_peak_nits } else { DEFAULT_PEAK_NITS };
        let game_nits = game.clamp(48.0, 500.0);
        let of = |percent: f32, low: f32, high: f32| (percent / 100.0).clamp(low, high);
        let grade = Self {
            active: true,
            game_nits,
            peak_nits: if peak > 0.0 { peak } else { reported }.clamp(48.0, 10_000.0).max(game_nits + 1.0),
            exposure: of(exposure, 0.0, 4.0),
            contrast: of(contrast, 0.1, 3.0),
            saturation: of(saturation, 0.0, 2.0),
            highlights: of(highlights, 0.05, 2.0),
            shadows: of(shadows, 0.0, 2.0),
            flare: of(flare, 0.0, 1.5),
            blowout: of(blowout, 0.0, 1.0),
            rolloff: of(rolloff, 0.25, 2.5),
            gamut,
            title_peak: reported,
        };
        (grade, white)
    }

    fn resolve(
        tonemap: Option<&str>,
        get: impl Fn(&str) -> Option<String>,
        display_peak_nits: f32,
    ) -> Self {
        if !enabled(tonemap) {
            return Self::default();
        }
        let game_nits = clamped(
            get("ENGINEHOOK_HDR_GAME_NITS")
                .or_else(|| get("ENGINEHOOK_HDR_PAPER_WHITE"))
                .as_deref(),
            DEFAULT_GAME_NITS,
            48.0,
            500.0,
        );
        let asked_peak = number(get("ENGINEHOOK_HDR_PEAK_NITS").as_deref(), 0.0);
        let reported_peak = if display_peak_nits.is_finite() && display_peak_nits > 0.0 {
            display_peak_nits
        } else {
            DEFAULT_PEAK_NITS
        };
        let peak = if asked_peak > 0.0 { asked_peak } else { reported_peak }.clamp(48.0, 10000.0);
        let gamut = get("ENGINEHOOK_HDR_GAMUT").map(|value| {
            matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "p3" | "dci_p3" | "dci-p3" | "1" | "true" | "on"
            )
        });
        Self {
            active: true,
            game_nits,
            peak_nits: peak.max(game_nits + 1.0),
            exposure: clamped(get("ENGINEHOOK_HDR_EXPOSURE").as_deref(), 1.0, 0.0, 4.0),
            contrast: clamped(get("ENGINEHOOK_HDR_CONTRAST").as_deref(), 1.0, 0.1, 3.0),
            saturation: clamped(get("ENGINEHOOK_HDR_SATURATION").as_deref(), 1.0, 0.0, 2.0),
            highlights: clamped(get("ENGINEHOOK_HDR_HIGHLIGHTS").as_deref(), 1.0, 0.05, 2.0),
            shadows: clamped(get("ENGINEHOOK_HDR_SHADOWS").as_deref(), 1.0, 0.0, 2.0),
            flare: clamped(get("ENGINEHOOK_HDR_FLARE").as_deref(), 0.0, 0.0, 1.5),
            blowout: clamped(get("ENGINEHOOK_HDR_BLOWOUT").as_deref(), 0.0, 0.0, 1.0),
            rolloff: clamped(
                get("ENGINEHOOK_HDR_ROLLOFF").as_deref(),
                DEFAULT_ROLLOFF,
                0.25,
                2.5,
            ),
            gamut: if gamut.unwrap_or(false) { 1.0 } else { 0.0 },
            title_peak: reported_peak,
        }
    }

    /// The HDR10 stage's root constants: SDR white, active flag, then the
    /// DRT controls in the same order as `compose.hlsl`'s cbuffer.
    pub(in crate::present) fn constants(&self, white_nits: f32) -> [f32; CONSTANTS] {
        [
            white_nits,
            if self.active { 1.0 } else { 0.0 },
            self.game_nits,
            self.peak_nits,
            self.exposure,
            self.contrast,
            self.saturation,
            self.highlights,
            self.shadows,
            self.flare,
            self.blowout,
            self.rolloff,
            self.gamut,
            self.title_peak,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn resolve(tonemap: Option<&str>, values: &[(&str, &str)], peak: f32) -> HdrGrade {
        let map: HashMap<&str, &str> = values.iter().copied().collect();
        HdrGrade::resolve(tonemap, |key| map.get(key).map(|value| (*value).to_owned()), peak)
    }

    #[test]
    fn off_unless_asked_and_adds_no_environment_reads() {
        for raw in [None, Some(""), Some("off"), Some("hdr10"), Some("vanilla"), Some("0")] {
            let grade = HdrGrade::resolve(raw, |_| panic!("off must not read grade settings"), 1000.0);
            assert!(!grade.active);
            assert_eq!(grade.constants(240.0), HdrGrade::default().constants(240.0));
        }
        for raw in ["photopic", " Photopic_DRT ", "renodx", "RENO4", "on", "1", "true", "2"] {
            assert!(resolve(Some(raw), &[], 1000.0).active, "{raw}");
        }
    }

    #[test]
    fn defaults_are_the_neutral_look() {
        let grade = resolve(Some("photopic"), &[], 1000.0);
        assert_eq!(
            grade.constants(240.0),
            [240.0, 1.0, 203.0, 1000.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 1.35, 0.0, 1000.0]
        );
    }

    #[test]
    fn the_menus_neutral_rows_are_the_neutral_look_and_off_is_off() {
        let mut look: HdrLook = [0, 0, 203, 0, 0, 100, 100, 100, 100, 100, 0, 0, 135];
        assert_eq!(HdrGrade::of_look(&look, 1000.0), (HdrGrade::default(), None));
        look[0] = 1;
        let (grade, white) = HdrGrade::of_look(&look, 1000.0);
        assert_eq!((grade, white), (resolve(Some("photopic"), &[], 1000.0), None));
        look = [1, 600, 250, 180, 1, 120, 90, 80, 110, 50, 20, 30, 200];
        let (grade, white) = HdrGrade::of_look(&look, 1000.0);
        assert_eq!(white, Some(180.0));
        assert_eq!(grade.constants(180.0), [180.0, 1.0, 250.0, 600.0, 1.2, 1.1, 0.5, 0.9, 0.8, 0.3, 0.2, 2.0, 1.0, 1000.0]);
        look[1] = 100;
        assert_eq!(HdrGrade::of_look(&look, 1000.0).0.peak_nits, 251.0, "peak stays above diffuse white");
        look[0] = 0;
        assert_eq!(HdrGrade::of_look(&look, 1000.0), (HdrGrade::default(), Some(180.0)), "the interface has its own row");
    }

    #[test]
    fn overrides_are_parsed_and_clamped() {
        let grade = resolve(
            Some("renodx"),
            &[
                ("ENGINEHOOK_HDR_GAME_NITS", " 300 "),
                ("ENGINEHOOK_HDR_PEAK_NITS", "0"),
                ("ENGINEHOOK_HDR_EXPOSURE", "9"),
                ("ENGINEHOOK_HDR_CONTRAST", "-2"),
                ("ENGINEHOOK_HDR_SATURATION", "0.5"),
                ("ENGINEHOOK_HDR_HIGHLIGHTS", "nan"),
                ("ENGINEHOOK_HDR_SHADOWS", "2"),
                ("ENGINEHOOK_HDR_FLARE", "0.25"),
                ("ENGINEHOOK_HDR_BLOWOUT", "3"),
                ("ENGINEHOOK_HDR_ROLLOFF", "0.1"),
                ("ENGINEHOOK_HDR_GAMUT", "DCI_P3"),
            ],
            600.0,
        );
        assert_eq!(
            grade.constants(203.0),
            [203.0, 1.0, 300.0, 600.0, 4.0, 0.1, 0.5, 1.0, 2.0, 0.25, 1.0, 0.25, 1.0, 600.0]
        );
        let peak = resolve(Some("on"), &[("ENGINEHOOK_HDR_PEAK_NITS", "50000")], 1000.0);
        assert_eq!(peak.constants(203.0)[3], 10_000.0);
        let low = resolve(Some("on"), &[("ENGINEHOOK_HDR_PEAK_NITS", "10")], 1000.0);
        assert_eq!(low.constants(203.0)[3], 204.0, "peak stays above diffuse white");
    }
}
