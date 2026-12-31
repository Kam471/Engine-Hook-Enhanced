//! The RenoDX HDR controls of the F10 menu's HDR tab.
//!
//! The present stage grades the title's HDR10 picture with RenoDX.4's
//! PhotopicDRT (`enginehook-d3d12`, `present/compose/grade.rs`); these are its
//! controls, live. The names, ranges and neutral values follow Tequila v1.0.0's
//! rows (`larp-game/src/reno4_rows.rs`, GPL-3.0-or-later, from
//! mqhaji/larp-more-better); a look value is a percentage here, 100 neutral.
//!
//! Tequila's other controls (scene grading, scotopic shift, local exposure,
//! bloom, lens flares, screen gradient, vignette) change the title's own
//! shaders and are not here.

/// One control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum HdrKnob {
    ToneMapper,
    PeakNits,
    GameNits,
    UiNits,
    Gamut,
    Exposure,
    Highlights,
    Shadows,
    Contrast,
    Saturation,
    Blowout,
    Flare,
    RollOff,
}

pub const HDR_KNOBS: usize = 13;

/// Diffuse white in nits: a list the menu steps through; a file may hold any
/// number between its ends.
const NITS: &[u16] = &[48, 80, 100, 120, 140, 160, 180, 203, 220, 240, 260, 280, 300, 350, 400, 450, 500];
/// The same with the automatic value first.
const UI_NITS: &[u16] = &[0, 48, 80, 100, 120, 140, 160, 180, 203, 220, 240, 260, 280, 300, 350, 400, 450, 500];
/// The screen's peak, automatic first.
const PEAKS: &[u16] = &[
    0, 400, 450, 500, 550, 600, 650, 700, 750, 800, 900, 1000, 1100, 1200, 1300, 1400, 1500, 1600, 1800, 2000, 2500, 3000, 4000, 10_000,
];
const fn fives<const N: usize>(from: u16) -> [u16; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = from + 5 * i as u16;
        i += 1;
    }
    out
}
const TO_200: &[u16] = &fives::<41>(0);
const FROM_10_TO_200: &[u16] = &fives::<39>(10);
const TO_100: &[u16] = &fives::<21>(0);
const FROM_25_TO_250: &[u16] = &fives::<46>(25);

impl HdrKnob {
    pub const ALL: [HdrKnob; HDR_KNOBS] = [
        HdrKnob::ToneMapper,
        HdrKnob::PeakNits,
        HdrKnob::GameNits,
        HdrKnob::UiNits,
        HdrKnob::Gamut,
        HdrKnob::Exposure,
        HdrKnob::Highlights,
        HdrKnob::Shadows,
        HdrKnob::Contrast,
        HdrKnob::Saturation,
        HdrKnob::Blowout,
        HdrKnob::Flare,
        HdrKnob::RollOff,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            HdrKnob::ToneMapper => "hdr_tone_mapper",
            HdrKnob::PeakNits => "hdr_peak_nits",
            HdrKnob::GameNits => "hdr_game_nits",
            HdrKnob::UiNits => "hdr_ui_nits",
            HdrKnob::Gamut => "hdr_gamut",
            HdrKnob::Exposure => "hdr_exposure",
            HdrKnob::Highlights => "hdr_highlights",
            HdrKnob::Shadows => "hdr_shadows",
            HdrKnob::Contrast => "hdr_contrast",
            HdrKnob::Saturation => "hdr_saturation",
            HdrKnob::Blowout => "hdr_blowout",
            HdrKnob::Flare => "hdr_flare",
            HdrKnob::RollOff => "hdr_rolloff",
        }
    }

    pub fn by_key(key: &str) -> Option<HdrKnob> {
        HdrKnob::ALL.into_iter().find(|knob| knob.key() == key)
    }

    pub const fn label(self) -> &'static str {
        match self {
            HdrKnob::ToneMapper => "Tone mapper",
            HdrKnob::PeakNits => "Peak brightness",
            HdrKnob::GameNits => "Game brightness",
            HdrKnob::UiNits => "Menu and HUD brightness",
            HdrKnob::Gamut => "Target colours",
            HdrKnob::Exposure => "Exposure",
            HdrKnob::Highlights => "Highlights",
            HdrKnob::Shadows => "Shadows",
            HdrKnob::Contrast => "Contrast",
            HdrKnob::Saturation => "Saturation",
            HdrKnob::Blowout => "Highlight blowout",
            HdrKnob::Flare => "Black depth (flare)",
            HdrKnob::RollOff => "Highlight roll-off",
        }
    }

    /// At most [`crate::knobs::ABOUT_MAX`] characters.
    pub const fn about(self) -> &'static str {
        match self {
            HdrKnob::ToneMapper => "RenoDX: the rows below work on the game's HDR picture.",
            HdrKnob::PeakNits => "Your screen's peak in nits. Auto: what the screen reports.",
            HdrKnob::GameNits => "The whole picture, not the HUD. 203: as the game has it.",
            HdrKnob::UiNits => "White of menus and HUD, in nits. Auto: as Windows says.",
            HdrKnob::Gamut => "P3 suits most screens; BT.2020 keeps the widest colours.",
            HdrKnob::Exposure => "Brightness before tone mapping. 100 % is neutral.",
            HdrKnob::Highlights => "Strength of the bright parts. 100 % is neutral.",
            HdrKnob::Shadows => "Brightness of the dark parts. 100 % is neutral.",
            HdrKnob::Contrast => "Contrast around middle grey. 100 % is neutral.",
            HdrKnob::Saturation => "Strength of all colours. 100 % is neutral.",
            HdrKnob::Blowout => "Turns the brightest highlights toward white. 0 % is off.",
            HdrKnob::Flare => "Washed out? Raise it: deepens what is close to black.",
            HdrKnob::RollOff => "How softly highlights reach the peak. 135 % is RenoDX's.",
        }
    }

    /// What the menu steps through; the first and the last are the ends of what
    /// the file takes ([`HdrKnob::takes`]).
    pub const fn choices(self) -> &'static [u16] {
        match self {
            HdrKnob::ToneMapper | HdrKnob::Gamut => &[0, 1],
            HdrKnob::PeakNits => PEAKS,
            HdrKnob::GameNits => NITS,
            HdrKnob::UiNits => UI_NITS,
            HdrKnob::Exposure | HdrKnob::Highlights | HdrKnob::Contrast => FROM_10_TO_200,
            HdrKnob::Shadows | HdrKnob::Saturation => TO_200,
            HdrKnob::Blowout | HdrKnob::Flare => TO_100,
            HdrKnob::RollOff => FROM_25_TO_250,
        }
    }

    pub const fn default(self) -> u16 {
        match self {
            HdrKnob::ToneMapper | HdrKnob::PeakNits | HdrKnob::UiNits | HdrKnob::Gamut | HdrKnob::Blowout | HdrKnob::Flare => 0,
            HdrKnob::GameNits => 203,
            HdrKnob::Exposure | HdrKnob::Highlights | HdrKnob::Shadows | HdrKnob::Contrast | HdrKnob::Saturation => 100,
            HdrKnob::RollOff => 135,
        }
    }

    /// The word of a value that is no number.
    const fn word(self, value: u16) -> Option<&'static str> {
        match (self, value) {
            (HdrKnob::ToneMapper, 0) => Some("game"),
            (HdrKnob::ToneMapper, _) => Some("renodx"),
            (HdrKnob::Gamut, 0) => Some("bt2020"),
            (HdrKnob::Gamut, _) => Some("p3"),
            (HdrKnob::PeakNits | HdrKnob::UiNits, 0) => Some("auto"),
            _ => None,
        }
    }

    /// Whether the file may hold the number `value`.
    fn takes(self, value: u16) -> bool {
        let choices = self.choices();
        match self {
            // Nothing between automatic and the darkest screen.
            HdrKnob::PeakNits | HdrKnob::UiNits => value >= 48 && value <= choices[choices.len() - 1],
            HdrKnob::ToneMapper | HdrKnob::Gamut => false,
            _ => value >= choices[0] && value <= choices[choices.len() - 1],
        }
    }

    pub fn parse(self, text: &str) -> Option<u16> {
        let text = text.trim();
        if let Some(value) = [0, 1].into_iter().find(|v| self.word(*v) == Some(text)) {
            return Some(value);
        }
        text.trim_end_matches('%').trim().parse().ok().filter(|value| self.takes(*value))
    }

    pub fn written(self, value: u16) -> String {
        self.word(value).map_or_else(|| value.to_string(), str::to_owned)
    }

    /// The value as the menu shows it.
    pub fn shown(self, value: u16) -> &'static str {
        use enginehook_text::t;
        match (self, value) {
            (HdrKnob::ToneMapper, 0) => "Game's own",
            (HdrKnob::ToneMapper, _) => "RenoDX (PhotopicDRT)",
            (HdrKnob::Gamut, 0) => "BT.2020",
            (HdrKnob::Gamut, _) => "DCI-P3",
            (HdrKnob::PeakNits | HdrKnob::UiNits, 0) => t::F10_AUTO.get(),
            (HdrKnob::PeakNits | HdrKnob::GameNits | HdrKnob::UiNits, _) => crate::cap::kept(format!("{value} nits")),
            _ => crate::cap::kept(format!("{value} %")),
        }
    }
}

/// Every control's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HdrLook([u16; HDR_KNOBS]);

impl Default for HdrLook {
    fn default() -> Self {
        HdrLook(HdrKnob::ALL.map(HdrKnob::default))
    }
}

impl HdrLook {
    pub const fn get(&self, knob: HdrKnob) -> u16 {
        self.0[knob as usize]
    }

    pub const fn set(&mut self, knob: HdrKnob, value: u16) {
        self.0[knob as usize] = value;
    }

    /// In the order of [`HdrKnob::ALL`].
    pub const fn values(&self) -> [u16; HDR_KNOBS] {
        self.0
    }

    /// One choice forward or back. A number of the file's own that is not in the
    /// list goes to its next neighbour in that direction.
    pub fn step(&mut self, knob: HdrKnob, forward: bool) {
        let (choices, now) = (knob.choices(), self.get(knob));
        let next = if choices.contains(&now) {
            crate::model::step(choices, now, forward)
        } else if forward {
            choices.iter().copied().find(|v| *v > now).unwrap_or(choices[0])
        } else {
            choices.iter().copied().rfind(|v| *v < now).unwrap_or(choices[choices.len() - 1])
        };
        self.set(knob, next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file;
    use crate::layout;
    use crate::menu::Tab;
    use crate::model::{Applies, Field, Settings};

    #[test]
    fn the_controls_are_in_their_own_order_and_start_neutral() {
        for (at, knob) in HdrKnob::ALL.into_iter().enumerate() {
            assert_eq!(knob as usize, at);
            assert!(knob.choices().contains(&knob.default()), "{knob:?}");
            assert!(knob.choices().is_sorted(), "{knob:?}");
            assert!(knob.about().len() <= crate::knobs::ABOUT_MAX, "{knob:?}");
            assert_eq!(HdrKnob::by_key(knob.key()), Some(knob));
            assert_eq!(Field::Hdr(knob).applies(), Applies::Now);
            assert_eq!(Tab::of(Field::Hdr(knob)), Tab::Hdr);
        }
        assert_eq!(HdrLook::default().get(HdrKnob::ToneMapper), 0, "off until the player turns it on");
    }

    #[test]
    fn every_choice_is_written_and_read_back() {
        for knob in HdrKnob::ALL {
            for &value in knob.choices() {
                let mut settings = Settings::default();
                settings.hdr_look.set(knob, value);
                let read = file::parse(&file::render(&settings)).expect("parsed");
                assert_eq!(read, settings, "{knob:?} {value}");
                assert!(!layout::value_text(&settings, Field::Hdr(knob)).is_empty());
            }
        }
    }

    #[test]
    fn a_file_may_hold_a_number_between_the_choices_and_nothing_outside() {
        let read = file::parse("hdr_game_nits = 210\nhdr_exposure = 103%\nhdr_peak_nits = 1450").expect("parsed");
        assert_eq!(read.hdr_look.get(HdrKnob::GameNits), 210);
        assert_eq!(read.hdr_look.get(HdrKnob::Exposure), 103);
        assert_eq!(layout::value_text(&read, Field::Hdr(HdrKnob::PeakNits)), "1450 nits");
        let mut look = read.hdr_look;
        look.step(HdrKnob::GameNits, true);
        assert_eq!(look.get(HdrKnob::GameNits), 220);
        look = read.hdr_look;
        look.step(HdrKnob::GameNits, false);
        assert_eq!(look.get(HdrKnob::GameNits), 203);
        for bad in ["hdr_game_nits = 12", "hdr_peak_nits = 20", "hdr_peak_nits = 20000", "hdr_exposure = 900", "hdr_gamut = 1", "hdr_flare = x"] {
            assert!(file::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_rows_say_why_they_do_nothing() {
        use crate::menu_view::refused_now;
        let mut settings = Settings::default();
        assert!(refused_now(&settings, Field::Hdr(HdrKnob::ToneMapper)).is_some(), "HDR is off");
        settings.hdr = true;
        assert_eq!(refused_now(&settings, Field::Hdr(HdrKnob::ToneMapper)), None);
        assert_eq!(refused_now(&settings, Field::Hdr(HdrKnob::UiNits)), None);
        assert!(refused_now(&settings, Field::Hdr(HdrKnob::Exposure)).is_some(), "the mapper is off");
        settings.step(Field::Hdr(HdrKnob::ToneMapper), true);
        assert_eq!(refused_now(&settings, Field::Hdr(HdrKnob::Exposure)), None);
        settings.reset(Field::Hdr(HdrKnob::ToneMapper));
        assert_eq!(settings, Settings { hdr: true, ..Settings::default() });
    }
}
