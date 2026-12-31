//! A share of a number of the title's own.

/// Percent of the title's own number, in the steps the menus offer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Share {
    /// The title's own: nothing is written.
    #[default]
    Full,
    P90,
    P80,
    P70,
    P60,
    P50,
}

impl Share {
    pub const ALL: [Share; 6] = [Share::P50, Share::P60, Share::P70, Share::P80, Share::P90, Share::Full];

    /// The value in the settings file.
    pub const fn key(self) -> &'static str {
        match self {
            Share::Full => "100",
            Share::P90 => "90",
            Share::P80 => "80",
            Share::P70 => "70",
            Share::P60 => "60",
            Share::P50 => "50",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Share::Full => enginehook_text::t::COMMON_DEFAULT.get(),
            Share::P90 => "90 %",
            Share::P80 => "80 %",
            Share::P70 => "70 %",
            Share::P60 => "60 %",
            Share::P50 => "50 %",
        }
    }

    pub const fn percent(self) -> u8 {
        match self {
            Share::Full => 100,
            Share::P90 => 90,
            Share::P80 => 80,
            Share::P70 => 70,
            Share::P60 => 60,
            Share::P50 => 50,
        }
    }

    /// The step of `percent`; another number is the title's own.
    pub const fn of_percent(percent: u8) -> Share {
        match percent {
            90 => Share::P90,
            80 => Share::P80,
            70 => Share::P70,
            60 => Share::P60,
            50 => Share::P50,
            _ => Share::Full,
        }
    }
}
