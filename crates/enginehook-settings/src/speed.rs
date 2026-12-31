//! Rows that trade a little of the picture or of the world for frames, live
//! but for three. At its first value every one but the film grain and the steady sun
//! shadows is the game as it is. From
//! EngineHook Revamped (`extras.rs`, GPL-3.0-or-later), there after Darner's
//! settings (`darner_game::settings`, GPL-3.0-or-later).

use crate::model::Applies;

/// One row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum SpeedKnob {
    /// How sharp a level the title's samplers take: its bias under an upscaler.
    TextureSharpness,
    /// What the streaming may load while driving fast.
    DrivingTextures,
    People,
    Cars,
    CarDetail,
    WaterLight,
    FarShadows,
    /// The grain and the texture the title lays over the whole picture. (No row for
    /// frames: here because it is as live as they are.)
    FilmGrain,
    /// The edges of the sun's shadows without the noise the title's own smoothing
    /// took out, where DLSS runs in its place. (No row for frames either.)
    SteadySun,
    /// Tequila's longer changes between far and near trees and objects. Off since
    /// 31 December: players saw cars appear on top of others with them, and they cost
    /// frames (every object drawn is looked at once more, trees are drawn twice longer).
    SmootherLod,
}

pub const SPEED_KNOBS: usize = 10;

/// [`SpeedKnob::TextureSharpness`]: the title's own, one level less, none.
pub const BIAS_OWN: f32 = 0.0;
pub const BIAS_LESS: f32 = 1.0;
pub const BIAS_NONE: f32 = 2.0;

/// The value in the file, the one in the menu, and the number.
pub type Choice = (&'static str, &'static str, f32);

const SHARPNESS: &[Choice] = &[("game", "Game", BIAS_OWN), ("softer", "Softer", BIAS_LESS), ("softest", "Softest (fastest)", BIAS_NONE)];
const DRIVING: &[Choice] = &[("game", "Game", 0.0), ("soft", "Sharper", 1.0), ("fine", "Sharpest", 2.0)];
const ON: &[Choice] = &[("on", "On", 1.0), ("off", "Off", 0.0)];
/// Off unless the player wants it: a player saw grain that came after half an hour
/// and stayed.
const OFF: &[Choice] = &[("off", "Off", 0.0), ("on", "On (game)", 1.0)];
const SMOOTHER: &[Choice] = &[("off", "Off (game)", 0.0), ("on", "On", 1.0)];
/// On at first: with DLSS the shadows of leaves boil without it.
const STEADY: &[Choice] = &[("on", "On", 1.0), ("off", "Off (game)", 0.0)];
const DENSITY: &[Choice] = &[
    ("100", "100 %", 1.0),
    ("125", "125 %", 1.25),
    ("150", "150 %", 1.5),
    ("0", "0 %", 0.0),
    ("10", "10 %", 0.1),
    ("25", "25 %", 0.25),
    ("40", "40 %", 0.4),
    ("50", "50 %", 0.5),
    ("65", "65 %", 0.65),
    ("75", "75 %", 0.75),
    ("85", "85 %", 0.85),
];
const DISTANCE: &[Choice] = &[
    ("100", "100 %", 1.0),
    ("125", "125 %", 1.25),
    ("150", "150 %", 1.5),
    ("25", "25 %", 0.25),
    ("50", "50 %", 0.5),
    ("65", "65 %", 0.65),
    ("75", "75 %", 0.75),
    ("85", "85 %", 0.85),
];

impl SpeedKnob {
    pub const ALL: [SpeedKnob; SPEED_KNOBS] = [
        SpeedKnob::TextureSharpness,
        SpeedKnob::DrivingTextures,
        SpeedKnob::People,
        SpeedKnob::Cars,
        SpeedKnob::CarDetail,
        SpeedKnob::WaterLight,
        SpeedKnob::FarShadows,
        SpeedKnob::FilmGrain,
        SpeedKnob::SteadySun,
        SpeedKnob::SmootherLod,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            SpeedKnob::TextureSharpness => "texture_sharpness",
            SpeedKnob::DrivingTextures => "driving_textures",
            SpeedKnob::People => "crowd_density",
            SpeedKnob::Cars => "traffic_density",
            SpeedKnob::CarDetail => "car_detail_distance",
            SpeedKnob::WaterLight => "water_light",
            SpeedKnob::FarShadows => "distant_rt_shadows",
            SpeedKnob::FilmGrain => "film_grain",
            SpeedKnob::SteadySun => "steady_sun_shadows",
            SpeedKnob::SmootherLod => "smoother_lod",
        }
    }

    pub fn by_key(key: &str) -> Option<SpeedKnob> {
        SpeedKnob::ALL.into_iter().find(|knob| knob.key() == key)
    }

    pub const fn label(self) -> &'static str {
        match self {
            SpeedKnob::TextureSharpness => "Texture sharpness",
            SpeedKnob::DrivingTextures => "Textures while driving",
            SpeedKnob::People => "Crowd density",
            SpeedKnob::Cars => "Traffic density",
            SpeedKnob::CarDetail => "Car detail distance",
            SpeedKnob::WaterLight => "Water light",
            SpeedKnob::FarShadows => "Distant RT shadows",
            SpeedKnob::FilmGrain => "Film grain",
            SpeedKnob::SteadySun => "Steady sun shadows",
            SpeedKnob::SmootherLod => "Smoother LOD changes",
        }
    }

    /// At most [`crate::knobs::ABOUT_MAX`] characters.
    pub const fn about(self) -> &'static str {
        match self {
            SpeedKnob::TextureSharpness => "Softer is faster with DLSS or FSR. Counts there only.",
            SpeedKnob::DrivingTextures => "Sharper at high speed takes more video memory.",
            SpeedKnob::People => "How many people are about. Fewer take less CPU time.",
            SpeedKnob::Cars => "How many cars drive and park. Fewer take less CPU time.",
            SpeedKnob::CarDetail => "How far cars keep full detail. Less helps in traffic.",
            SpeedKnob::WaterLight => "Off: water is darker and bluer, and a little faster.",
            SpeedKnob::FarShadows => "Off: far lamps cast no ray traced shadows. A bit faster.",
            SpeedKnob::FilmGrain => "On: the game may lay grain over the whole picture.",
            SpeedKnob::SteadySun => "With DLSS: calmer tree shadows. Soft shadows start at Low.",
            SpeedKnob::SmootherLod => "On: trees and objects fade in. Costs FPS, cars may pop in.",
        }
    }

    /// The first is the one without a choice: the title's own, but for the
    /// film grain and the steady sun shadows.
    pub const fn choices(self) -> &'static [Choice] {
        match self {
            SpeedKnob::TextureSharpness => SHARPNESS,
            SpeedKnob::DrivingTextures => DRIVING,
            SpeedKnob::People | SpeedKnob::Cars => DENSITY,
            SpeedKnob::CarDetail => DISTANCE,
            SpeedKnob::WaterLight | SpeedKnob::FarShadows => ON,
            SpeedKnob::FilmGrain => OFF,
            SpeedKnob::SteadySun => STEADY,
            SpeedKnob::SmootherLod => SMOOTHER,
        }
    }

    /// The title makes its samplers once, at its start, and the shaders are there by then.
    pub const fn applies(self) -> Applies {
        match self {
            SpeedKnob::TextureSharpness | SpeedKnob::SteadySun | SpeedKnob::SmootherLod => Applies::NextLaunch,
            _ => Applies::Now,
        }
    }
}

/// What is chosen: for each its place among the choices.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Speed([u8; SPEED_KNOBS]);

impl Speed {
    pub fn choice(&self, knob: SpeedKnob) -> Choice {
        knob.choices()[usize::from(self.0[knob as usize])]
    }

    pub fn value(&self, knob: SpeedKnob) -> f32 {
        self.choice(knob).2
    }

    /// Chooses by place; one that is none changes nothing.
    pub fn set(&mut self, knob: SpeedKnob, at: usize) {
        if at < knob.choices().len() {
            self.0[knob as usize] = at as u8;
        }
    }

    /// The next one up or down by its number; the ends meet.
    pub fn step(&mut self, knob: SpeedKnob, forward: bool) {
        let order = knob.in_order();
        let now = order.iter().position(|&at| at == usize::from(self.0[knob as usize])).unwrap_or(0);
        let by = if forward { 1 } else { order.len() - 1 };
        self.set(knob, order[(now + by) % order.len()]);
    }
}

impl SpeedKnob {
    /// The places of the choices as the rows show them: numbers from the least on,
    /// others as they stand.
    pub fn in_order(self) -> Vec<usize> {
        let choices = self.choices();
        let mut order: Vec<usize> = (0..choices.len()).collect();
        if matches!(self, SpeedKnob::People | SpeedKnob::Cars | SpeedKnob::CarDetail) {
            order.sort_by(|&a, &b| choices[a].2.total_cmp(&choices[b].2));
        }
        order
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::Tab;
    use crate::model::{Field, Settings};
    use crate::{file, layout};

    #[test]
    fn every_choice_is_a_row_and_is_written_and_read_back() {
        for (place, knob) in SpeedKnob::ALL.into_iter().enumerate() {
            let field = Field::Speed(knob);
            assert_eq!((knob as usize, SpeedKnob::by_key(knob.key())), (place, Some(knob)));
            assert!(knob.about().len() <= crate::knobs::ABOUT_MAX && knob.about().is_ascii(), "{knob:?}");
            assert!(Tab::of(field).rows(false).contains(&crate::menu::Row::Set(field)), "{knob:?}");
            assert_eq!(field.applies(), knob.applies());
            for (at, choice) in knob.choices().iter().enumerate() {
                assert_eq!(knob.choices().iter().filter(|c| c.0 == choice.0).count(), 1);
                let mut settings = Settings::default();
                settings.speed.set(knob, at);
                assert_eq!(layout::value_text(&settings, field), choice.1);
                assert_eq!(file::parse(&file::render(&settings)).expect("parsed"), settings);
                settings.reset(field);
                assert_eq!(settings, Settings::default());
            }
            assert!(file::parse(&format!("{} = perhaps", knob.key())).is_err());
        }
    }

    #[test]
    fn without_a_choice_the_game_is_as_it_was() {
        let usual = Speed::default();
        for knob in [SpeedKnob::People, SpeedKnob::Cars, SpeedKnob::CarDetail, SpeedKnob::WaterLight, SpeedKnob::FarShadows] {
            assert_eq!(usual.value(knob), 1.0, "{knob:?}");
        }
        assert_eq!((usual.value(SpeedKnob::TextureSharpness), usual.choice(SpeedKnob::DrivingTextures).0), (BIAS_OWN, "game"));
        assert_eq!(usual.value(SpeedKnob::FilmGrain), 0.0, "off unless wanted");
        assert_eq!(usual.value(SpeedKnob::SteadySun), 1.0, "on unless not wanted");
        assert_eq!(usual.value(SpeedKnob::SmootherLod), 0.0, "the title's own changes");
    }

    /// Its library is loaded for a start with it on: turned on later it waits for
    /// the next one, and nothing counts on its frames before.
    #[test]
    fn frame_generation_waits_for_a_start_that_has_it() {
        use crate::model::Applies;
        assert_eq!(Field::FrameGeneration.applies(), Applies::Now, "loaded, as nothing else was said");
        let mut settings = Settings::default();
        assert!(!settings.starts_with_generated_frames());
        settings.step(Field::FrameGeneration, true);
        assert!(settings.starts_with_generated_frames());
        assert!("The game was started with it off: begins at the next start.".len() <= crate::knobs::ABOUT_MAX);
    }

    #[test]
    fn the_steps_go_by_the_numbers() {
        let mut speed = Speed::default();
        speed.step(SpeedKnob::Cars, false);
        assert_eq!(speed.value(SpeedKnob::Cars), 0.85);
        for _ in 0..3 {
            speed.step(SpeedKnob::Cars, true);
        }
        assert_eq!(speed.value(SpeedKnob::Cars), 1.5);
        speed.step(SpeedKnob::Cars, true);
        assert_eq!(speed.value(SpeedKnob::Cars), 0.0, "the ends meet");
    }

    /// EngineHook 3.4 has the two rows itself, in other steps and one by another name.
    #[test]
    fn the_people_and_the_traffic_of_enginehooks_own_file_are_kept() {
        let of = |text: &str| crate::file::parse(text).map(|s| (s.speed.choice(SpeedKnob::People).0, s.speed.choice(SpeedKnob::Cars).0));
        assert_eq!(of("people_density = 50\ntraffic_density = 100"), Ok(("50", "100")));
        assert_eq!(of("people_density = 60\ntraffic_density = 90"), Ok(("65", "85")));
        assert_eq!(of("people_density = 70\ntraffic_density = 80"), Ok(("75", "75")));
        assert_eq!(of("crowd_density = 150\ntraffic_density = 0"), Ok(("150", "0")), "ours as before");
    }
}
