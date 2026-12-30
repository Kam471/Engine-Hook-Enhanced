//! How hard the pads shake: rows of the F10 menu, live. The grips, in percent
//! of the title's own levels, and the motors in an Xbox pad's triggers, which
//! tell of the vehicle (`enginehook_pads::impulse`).

/// The grips, in percent; above 100 what is strong already stays at its most.
pub const RUMBLES: &[u8] = &[0, 25, 50, 75, 100, 125, 150];

pub fn rumble_label(percent: u8) -> &'static str {
    match percent {
        0 => "Off",
        25 => "25 %",
        50 => "50 %",
        75 => "75 %",
        100 => "100 %",
        125 => "125 %",
        _ => "150 %",
    }
}

/// Off at first: with it a pad is written by Windows.Gaming.Input for all four
/// motors, and players had them run wild. Off leaves the pad to XInput alone, as
/// EngineHook has it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TriggerRumble {
    #[default]
    Off,
    Low,
    Medium,
    High,
}

impl TriggerRumble {
    pub const ALL: [TriggerRumble; 4] = [TriggerRumble::Off, TriggerRumble::Low, TriggerRumble::Medium, TriggerRumble::High];

    pub const fn key(self) -> &'static str {
        match self {
            TriggerRumble::Off => "off",
            TriggerRumble::Low => "low",
            TriggerRumble::Medium => "medium",
            TriggerRumble::High => "high",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            TriggerRumble::Off => "Off",
            TriggerRumble::Low => "Low",
            TriggerRumble::Medium => "Medium",
            TriggerRumble::High => "High",
        }
    }

    /// Of the model's own strength, in percent.
    pub const fn percent(self) -> u8 {
        match self {
            TriggerRumble::Off => 0,
            TriggerRumble::Low => 35,
            TriggerRumble::Medium => 65,
            TriggerRumble::High => 100,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Applies, Field, Settings};
    use crate::{file, layout};

    #[test]
    fn it_starts_off_and_every_choice_is_written_and_read_back() {
        assert_eq!(Settings::default().trigger_rumble, TriggerRumble::Off);
        assert_eq!(file::parse("trigger_rumble = low").expect("parsed"), Settings::default(), "the first files wrote Low unasked");
        assert_eq!(Field::TriggerRumble.applies(), Applies::Now);
        assert!(TriggerRumble::ALL.is_sorted_by_key(|v| v.percent()));
        for trigger_rumble in TriggerRumble::ALL {
            let settings = Settings { trigger_rumble, ..Settings::default() };
            assert_eq!(file::parse(&file::render(&settings)).expect("parsed"), settings);
            assert_eq!(layout::value_text(&settings, Field::TriggerRumble), trigger_rumble.label());
        }
        assert!(file::parse("xbox_trigger_rumble = loud").is_err());
        assert_eq!((Settings::default().rumble, Field::Rumble.applies()), (100, Applies::Now));
        for &rumble in RUMBLES {
            let settings = Settings { rumble, ..Settings::default() };
            assert_eq!(file::parse(&file::render(&settings)).expect("parsed"), settings);
            assert!(layout::value_text(&settings, Field::Rumble).starts_with(if rumble == 0 { "Off".into() } else { rumble.to_string() }.as_str()));
        }
        assert!(file::parse("rumble = 60").is_err());
    }
}
