//! How hard the motors in an Xbox pad's triggers tell of the vehicle
//! (`enginehook_pads::impulse`): a row of the F10 menu, live.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TriggerRumble {
    Off,
    #[default]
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
    fn it_starts_low_and_every_choice_is_written_and_read_back() {
        assert_eq!(Settings::default().trigger_rumble, TriggerRumble::Low);
        assert_eq!(Field::TriggerRumble.applies(), Applies::Now);
        assert!(TriggerRumble::ALL.is_sorted_by_key(|v| v.percent()));
        for trigger_rumble in TriggerRumble::ALL {
            let settings = Settings { trigger_rumble, ..Settings::default() };
            assert_eq!(file::parse(&file::render(&settings)).expect("parsed"), settings);
            assert_eq!(layout::value_text(&settings, Field::TriggerRumble), trigger_rumble.label());
        }
        assert!(file::parse("trigger_rumble = loud").is_err());
    }
}
