//! The output on a screen wider than 16:9 (`wide_output`): one of the usual
//! 21:9, 12:5 and 32:9 sizes in place of the 16:9 size of
//! `internal_resolution`.
//!
//! Read at the start of the game only: the title makes its interface for the
//! shape it starts with. While a wide size is chosen the output resolution
//! row of the F10 menu shows it and does not step; the upscaler and its
//! render scale change in game as before.

/// The widest scene the title lights: its light list holds the column of a
/// 16-pixel tile in eight bits. A wider scene is dark from this column on, so
/// a wider output is drawn through an upscaler that renders within it.
pub const LIT_WIDTH: u32 = 4096;

/// The wide output, or none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WideOutput {
    /// The 16:9 size of `internal_resolution`.
    #[default]
    Off,
    W2560x1080,
    W3440x1440,
    /// The 32:10 shape added by Tequila v1.0.0 (3840x1200).
    W3840x1200,
    W3840x1600,
    W3840x1080,
    W5120x1440,
    W5120x2160,
    /// The player's own size, of any shape (`wide_output = 2560x1600`).
    Custom(u16, u16),
}

/// Why a size is not one the title can be given. After EngineHook Revamped 0.1.4
/// (GPL-3.0-or-later).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WrongSize {
    /// Not a width, an `x` and a height.
    Unreadable,
    Odd,
    TooSmall,
    TooLarge,
    /// So wide that the interface would not fit a texture.
    Wide,
}

impl WrongSize {
    pub const fn text(self) -> &'static str {
        match self {
            WrongSize::Unreadable => "write a width and a height, such as 3840x1920",
            WrongSize::Odd => "the width and the height must be even numbers",
            WrongSize::TooSmall => "640x360 is the smallest size",
            WrongSize::TooLarge => "7680x2880 is the largest size",
            WrongSize::Wide => "it is too wide for its height",
        }
    }
}

impl WideOutput {
    /// Off first, then by shape (21:9, 32:10, 12:5, 32:9) and size.
    pub const ALL: [WideOutput; 8] = [
        WideOutput::Off,
        WideOutput::W2560x1080,
        WideOutput::W3440x1440,
        WideOutput::W5120x2160,
        WideOutput::W3840x1200,
        WideOutput::W3840x1600,
        WideOutput::W3840x1080,
        WideOutput::W5120x1440,
    ];

    /// The output (and client) extent in pixels; `None` when off.
    pub const fn size(self) -> Option<(u32, u32)> {
        match self {
            WideOutput::Off => None,
            WideOutput::W2560x1080 => Some((2560, 1080)),
            WideOutput::W3440x1440 => Some((3440, 1440)),
            WideOutput::W3840x1200 => Some((3840, 1200)),
            WideOutput::W3840x1600 => Some((3840, 1600)),
            WideOutput::W3840x1080 => Some((3840, 1080)),
            WideOutput::W5120x1440 => Some((5120, 1440)),
            WideOutput::W5120x2160 => Some((5120, 2160)),
            WideOutput::Custom(w, h) => Some((w as u32, h as u32)),
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            WideOutput::Off => "off",
            WideOutput::W2560x1080 => "2560x1080",
            WideOutput::W3440x1440 => "3440x1440",
            WideOutput::W3840x1200 => "3840x1200",
            WideOutput::W3840x1600 => "3840x1600",
            WideOutput::W3840x1080 => "3840x1080",
            WideOutput::W5120x1440 => "5120x1440",
            WideOutput::W5120x2160 => "5120x2160",
            WideOutput::Custom(w, h) => crate::cap::kept(format!("{w}x{h}")),
        }
    }

    /// The file's value: one of the list, or a size of the player's own. An odd
    /// side, or one no part of the renderer was made for, is refused. The height
    /// ends at 2880, the tallest output of `internal_resolution`.
    pub fn parse(text: &str) -> Result<WideOutput, WrongSize> {
        let text = text.trim();
        if text.eq_ignore_ascii_case("off") {
            return Ok(WideOutput::Off);
        }
        let side = |side: &str| {
            let side = side.trim();
            let digits = (1..=5).contains(&side.len()) && side.bytes().all(|b| b.is_ascii_digit());
            if digits { side.parse::<u32>().map_err(|_| WrongSize::Unreadable) } else { Err(WrongSize::Unreadable) }
        };
        let (width, height) = text.split_once(['x', 'X']).ok_or(WrongSize::Unreadable)?;
        let (w, h) = (side(width)?, side(height)?);
        if let Some(known) = Self::ALL.into_iter().find(|v| v.size() == Some((w, h))) {
            return Ok(known);
        }
        if w % 2 != 0 || h % 2 != 0 {
            Err(WrongSize::Odd)
        } else if w < 640 || h < 360 {
            Err(WrongSize::TooSmall)
        } else if w > 7680 || h > 2880 {
            Err(WrongSize::TooLarge)
        } else if w * 9 > h * 64 {
            // The interface's plane is as tall as the title's own and of the output's
            // shape: past this it is wider than a texture can be.
            Err(WrongSize::Wide)
        } else {
            Ok(WideOutput::Custom(w as u16, h as u16))
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WideOutput::Off => "Off (16:9)",
            WideOutput::W2560x1080 => "2560 x 1080",
            WideOutput::W3440x1440 => "3440 x 1440",
            WideOutput::W3840x1200 => "3840 x 1200",
            WideOutput::W3840x1600 => "3840 x 1600",
            WideOutput::W3840x1080 => "3840 x 1080",
            WideOutput::W5120x1440 => "5120 x 1440",
            WideOutput::W5120x2160 => "5120 x 2160",
            WideOutput::Custom(w, h) => crate::cap::kept(format!("{w} x {h}")),
        }
    }

    /// The choices for a main monitor of `monitor` pixels: off, and the wide
    /// sizes that fit a monitor wider than 16:9. Off alone on a 16:9 or
    /// narrower monitor and when the monitor is not known.
    pub fn offered(monitor: Option<(u32, u32)>) -> Vec<WideOutput> {
        let fits = |v: &WideOutput| match (v.size(), monitor) {
            (None, _) => true,
            (Some((w, h)), Some((mw, mh))) => u64::from(mw) * 9 > u64::from(mh) * 16 && w <= mw && h <= mh,
            (Some(_), None) => false,
        };
        Self::ALL.into_iter().filter(fits).collect()
    }

    /// The choices of the player's own size: off, the monitor's own size when no
    /// size of `internal_resolution` has its shape, the usual sizes that fit it (on
    /// a monitor of another shape with black bars), and `self`.
    pub fn own_choices(self, monitor: Option<(u32, u32)>) -> Vec<WideOutput> {
        let own = monitor.filter(|(w, h)| w * 9 != h * 16).and_then(|(w, h)| WideOutput::parse(&format!("{w}x{h}")).ok());
        let fits = |v: &WideOutput| v.size().zip(monitor).is_some_and(|((w, h), (mw, mh))| w <= mw && h <= mh);
        let usual = [WideOutput::Custom(3840, 1920)].into_iter().chain(Self::ALL).filter(fits);
        let mut all = vec![WideOutput::Off];
        for one in own.into_iter().chain(usual).chain([self]) {
            if !all.contains(&one) {
                all.push(one);
            }
        }
        all
    }

    /// The wide size that is exactly the monitor's, else off.
    pub fn of_monitor(monitor: Option<(u32, u32)>) -> WideOutput {
        Self::ALL.into_iter().find(|v| v.size().is_some() && v.size() == monitor).unwrap_or(WideOutput::Off)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file;
    use crate::model::{Field, InternalResolution, Settings, Upscaler};

    #[test]
    fn a_size_that_cannot_be_used_says_why() {
        for (text, why) in [
            ("", WrongSize::Unreadable),
            ("3840", WrongSize::Unreadable),
            ("-3840x1920", WrongSize::Unreadable),
            ("3840x1920x2", WrongSize::Unreadable),
            ("99999999999x2", WrongSize::Unreadable),
            ("3841x1920", WrongSize::Odd),
            ("0x0", WrongSize::TooSmall),
            ("7682x2160", WrongSize::TooLarge),
            ("7680x360", WrongSize::Wide),
        ] {
            assert_eq!(WideOutput::parse(text), Err(why), "{text}");
        }
        assert_eq!(WideOutput::parse(" 3840 X 1920 "), Ok(WideOutput::Custom(3840, 1920)));
        assert_eq!(WideOutput::parse("3440x1440"), Ok(WideOutput::W3440x1440));
        let refused = file::parse("fps_cap = 60\nwide_output = 3841x2400").unwrap_err();
        assert!(refused.told().contains("cannot be 3841x2400") && refused.told().contains("WIDTHxHEIGHT in even numbers"), "{}", refused.told());
    }

    #[test]
    fn a_monitor_is_offered_its_own_size_and_the_usual_ones_that_fit_it() {
        let offered = |now: WideOutput, monitor| now.own_choices(monitor).into_iter().map(WideOutput::key).collect::<Vec<_>>();
        assert_eq!(offered(WideOutput::Off, Some((2880, 1200))), ["off", "2880x1200", "2560x1080"]);
        assert_eq!(offered(WideOutput::Off, Some((2560, 1440))), ["off", "2560x1080"]);
        assert_eq!(offered(WideOutput::Custom(3000, 1000), Some((1920, 1200))), ["off", "1920x1200", "3000x1000"]);
        assert_eq!(offered(WideOutput::Off, None), ["off"]);
    }

    #[test]
    fn a_wide_monitor_is_offered_the_wide_sizes_that_fit_it() {
        use WideOutput::*;
        assert_eq!(WideOutput::offered(Some((3440, 1440))), [Off, W2560x1080, W3440x1440]);
        assert_eq!(WideOutput::offered(Some((3840, 1200))), [Off, W2560x1080, W3840x1200, W3840x1080]);
        assert_eq!(WideOutput::offered(Some((5120, 1440))), [Off, W2560x1080, W3440x1440, W3840x1200, W3840x1080, W5120x1440]);
        assert_eq!(WideOutput::offered(Some((3840, 1600))), [Off, W2560x1080, W3440x1440, W3840x1200, W3840x1600, W3840x1080]);
        assert_eq!(WideOutput::offered(Some((5120, 2160))).len(), 8);
        for sixteen_nine in [Some((2560, 1440)), Some((3840, 2160)), Some((1920, 1200)), None] {
            assert_eq!(WideOutput::offered(sixteen_nine), [Off], "{sixteen_nine:?}");
        }
        assert_eq!(WideOutput::of_monitor(Some((3440, 1440))), W3440x1440);
        assert_eq!(WideOutput::of_monitor(Some((3840, 1200))), W3840x1200);
        assert_eq!(WideOutput::of_monitor(Some((3840, 2160))), Off);
        assert_eq!(WideOutput::of_monitor(Some((3441, 1440))), Off, "only a size of the list");
        assert_eq!(WideOutput::of_monitor(None), Off);
    }

    #[test]
    fn off_is_the_default_and_leaves_every_size_as_it_was() {
        let settings = Settings::default();
        assert_eq!(settings.wide, WideOutput::Off);
        for internal in InternalResolution::ALL {
            let settings = Settings { internal, upscaler: Upscaler::Temporal, ..Settings::default() };
            assert_eq!(settings.output_size(), internal.size());
        }
        // A file without the key, and one that says off, are the same settings.
        assert_eq!(file::parse("wide_output = off"), file::parse(""));
        assert!(file::render(&settings).contains("\nwide_output = off\n"));
    }

    #[test]
    fn a_wide_size_is_the_output_and_the_render_size_follows_it() {
        let wide = file::parse("wide_output = 3440x1440\nupscaler = fsr\nrender_scale = 67").expect("parsed");
        assert_eq!((wide.wide, wide.output_size()), (WideOutput::W3440x1440, (3440, 1440)));
        assert_eq!(wide.render_size(), crate::model::fsr4_render((3440, 1440), 67));
        assert_eq!(file::parse(&file::render(&wide)).as_ref(), Ok(&wide), "written and read back");
        for bad in ["3001x1000", "3000", "600x400", "8000x2000", "3840x4320", "0x0", "7680x360", "axb"] {
            assert!(file::parse(&format!("wide_output = {bad}")).is_err(), "{bad}");
        }
        // The menu's row shows the size and does not step.
        let mut stepped = wide.clone();
        stepped.step(Field::Internal, true);
        assert_eq!(stepped, wide);
        assert_eq!(crate::layout::value_text(&wide, Field::Internal), "3440 x 1440");
    }

    #[test]
    fn dlss_draws_an_even_scene_at_every_wide_size() {
        for wide in WideOutput::ALL.into_iter().filter(|v| v.size().is_some()) {
            for render_scale in crate::model::RENDER_SCALES {
                let at = |upscaler| Settings { wide, upscaler, render_scale, ..Settings::default() }.render_size();
                let ((w, h), (full_w, full_h)) = (at(Upscaler::Dlss), at(Upscaler::Temporal));
                assert!(w % 2 == 0 && h % 2 == 0, "{} at {render_scale} %: {w}x{h}", wide.key());
                assert!(full_w - w <= full_w / 50 && full_h - h <= full_h / 50, "{}: {w}x{h} of {full_w}x{full_h}", wide.key());
            }
        }
        let quality = Settings { wide: WideOutput::W3440x1440, upscaler: Upscaler::Dlss, render_scale: 67, ..Settings::default() };
        eprintln!("3440x1440 at 67 %: {:?}", quality.render_size());
    }

    #[test]
    fn a_size_of_the_players_own_is_taken_as_it_is() {
        for (text, size) in [("2560x1600", (2560, 1600)), ("1920X1200", (1920, 1200)), ("3000x1000", (3000, 1000)), ("1280x720", (1280, 720))] {
            let read = file::parse(&format!("wide_output = {text}")).expect(text);
            assert_eq!((read.wide.size(), read.output_size()), (Some(size), size));
            assert_eq!(file::parse(&file::render(&read)).as_ref(), Ok(&read), "written and read back");
        }
        assert_eq!(WideOutput::parse("3440x1440"), Ok(WideOutput::W3440x1440), "a size of the list stays that one");
        assert_eq!(WideOutput::Custom(2560, 1600).label(), "2560 x 1600");
    }

    #[test]
    fn a_scene_wider_than_the_title_lights_goes_through_an_upscaler() {
        let at = |wide, upscaler, render_scale| Settings { wide, upscaler, render_scale, ..Settings::default() };
        // 3840 wide is drawn without one, as 3840x2160 is.
        assert!(at(WideOutput::W3840x1200, Upscaler::Native, 100).drawable());
        assert!(at(WideOutput::W3840x1600, Upscaler::Native, 100).drawable());
        assert!(at(WideOutput::W3840x1080, Upscaler::Native, 100).drawable());
        // 5120 wide: 77 % renders 3942 wide, 100 % does not fit.
        for wide in [WideOutput::W5120x1440, WideOutput::W5120x2160] {
            assert!(!at(wide, Upscaler::Native, 100).drawable());
            assert!(!at(wide, Upscaler::Temporal, 100).drawable());
            assert!(at(wide, Upscaler::Temporal, 77).drawable());
            assert!(at(wide, Upscaler::Rockstar, 67).drawable());
            // Stepping the upscaler passes over what cannot be drawn, and a
            // file that asks for it gets the title's own upscaler: the size,
            // which only a new start can change, stays.
            let mut stepped = at(wide, Upscaler::Temporal, 77);
            stepped.step(Field::RenderScale, false);
            assert!(stepped.drawable() && stepped.wide == wide);
            let read = file::parse(&format!("wide_output = {}\nupscaler = native", wide.key())).expect("parsed");
            assert_eq!((read.wide, read.upscaler), (wide, Upscaler::Rockstar));
        }
        // The 16:9 rule is as it was: 5120x2880 at 77 % renders 3942 wide.
        let five = Settings { internal: InternalResolution::P2880, upscaler: Upscaler::Temporal, render_scale: 77, ..Settings::default() };
        assert!(five.drawable());
    }
}
