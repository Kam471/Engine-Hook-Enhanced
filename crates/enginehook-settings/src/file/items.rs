//! What stands in the settings file: every setting with its key, its value and
//! the words above it, in the order of the settings menu.
//!
//! The parser takes a key only from here ([`by_key`]), and everything the
//! file says of a setting is a `match` without a rest or comes from the tables of
//! the menus: a setting without its words, its values and an example is not
//! read at all, or does not compile.

use std::sync::LazyLock;

use enginehook_text::{Text, t};

use crate::fixes::Fix;
use crate::group::{Page, State};
use crate::knobs::{self, KNOBS, Kind};
use crate::layout;
use crate::menu::{Row, Tab};
use crate::hdr::HdrKnob;
use crate::model::{Applies, CopyRoute, Field, FpsCap, MAX_CONVERSION_THREADS, PresentMode, RayReconstruction, Settings, Upscaler};
use crate::order;
use crate::profiles::{Profile, in_force};
use crate::wide::WideOutput;

use super::{AUTO, FIRST_START, NONE, TITLE_OWN};
use crate::first_start::Undecided;

/// The name and the help of the conversion's threads, for the launcher too.
pub const THREADS: (&str, &str) = ("Conversion threads", "Auto follows the PC. Fewer leave it freer and need less memory");

/// One setting of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    /// A row of the settings menu.
    Row(Field),
    Only(Only),
    Fix(Fix),
}

/// A setting the menu in the game does not have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Only {
    WideOutput,
    Streamline,
    Fsr4Folder,
    HiddenAchievements,
    Threads,
    CopyQueue,
    EarlySubmit,
    RecordersPriority,
    RenderPriority,
    RtGather,
}

impl Only {
    const ALL: [Only; 10] = [
        Only::WideOutput,
        Only::Streamline,
        Only::Fsr4Folder,
        Only::HiddenAchievements,
        Only::Threads,
        Only::CopyQueue,
        Only::EarlySubmit,
        Only::RecordersPriority,
        Only::RenderPriority,
        Only::RtGather,
    ];
}

/// The groups of the file, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Section {
    Display,
    Upscaler,
    Nvidia,
    Hdr,
    Graphics,
    Advanced,
    Effects,
    Overlay,
    Game,
    Preparation,
    Fixes,
    Tests,
}

impl Section {
    /// Its name, and what holds for all of it.
    pub fn words(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Section::Display => (t::F10_TAB_DISPLAY.english(), &[]),
            Section::Upscaler => (t::F10_UPSCALER.english(), &[]),
            Section::Nvidia => (
                "NVIDIA: DLSS, Ray Reconstruction, frame generation, Reflex",
                &["Only for NVIDIA cards, with NVIDIA's files in the folder streamline beside the program (get-files.cmd brings them)."],
            ),
            Section::Hdr => (
                "HDR",
                &["The controls work over the game's own HDR10 picture, while the main screen has HDR on in Windows."],
            ),
            Section::Graphics => (
                t::F10_TAB_GRAPHICS.english(),
                &[
                    "title is the game's own value. A line with title follows the game, also when an update changes it.",
                    "Only the game's own values were tested. Everything else here is experimental.",
                ],
            ),
            Section::Advanced => (
                "Graphics, advanced",
                &["Experimental: these can crash the game, break the picture or slow it down. Change one at a time."],
            ),
            Section::Effects => (
                t::F10_GROUP_SCREEN_EFFECTS.english(),
                &["on: drawn as the game does. off: left out. The first start after a change prepares a few shaders first."],
            ),
            Section::Overlay => ("Performance display and settings menu", &[]),
            Section::Game => (
                "Game and controls",
                &["Controllers and mouse are in enginehook-settings.txt, the keys in enginehook-keys.ini."],
            ),
            Section::Preparation => ("Preparation", &["The work done before the game starts."]),
            Section::Fixes => ("Fixes", &["Corrections of faults of the game itself. off installs nothing."]),
            Section::Tests => (
                "For developers and testers",
                &[
                    "Nothing here is needed to play. These are not set: the line with # in front is only an example,",
                    "and it counts when you take the # away.",
                ],
            ),
        }
    }
}

/// Every setting with its key, in the order of the file.
static ALL: LazyLock<Vec<(String, Item)>> = LazyLock::new(|| {
    let rows = Tab::ALL.into_iter().flat_map(|tab| tab.rows(true));
    let rows = rows.filter_map(|row| if let Row::Set(field) = row { Some(Item::Row(field)) } else { None });
    let others = Only::ALL.map(Item::Only).into_iter().chain(Fix::ALL.map(Item::Fix));
    let mut all: Vec<_> = rows.chain(others).filter_map(|item| Some((item.key()?, item))).collect();
    all.sort_by_key(|(_, item)| item.section());
    all
});

pub(super) fn all() -> &'static [(String, Item)] {
    &ALL
}

pub(super) fn by_key(key: &str) -> Option<Item> {
    ALL.iter().find(|(known, _)| known == key).map(|(_, item)| *item)
}

fn on_off(on: bool) -> String {
    if on { "on" } else { "off" }.to_owned()
}

fn switch(value: &str) -> Option<bool> {
    match value {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

impl Item {
    /// Its key in the file; `None`: it has no line.
    fn key(self) -> Option<String> {
        let field = match self {
            Item::Row(field) => field,
            Item::Fix(fix) => return Some(fix.key().to_owned()),
            Item::Only(only) => {
                let key = match only {
                    Only::WideOutput => "wide_output",
                    Only::Streamline => "streamline",
                    Only::Fsr4Folder => "fsr4_dll_dir",
                    Only::HiddenAchievements => "show_hidden_achievements",
                    Only::Threads => "conversion_threads",
                    Only::CopyQueue => "copy_queue",
                    Only::EarlySubmit => "early_submit",
                    Only::RecordersPriority => "recorders_priority",
                    Only::RenderPriority => "render_priority",
                    Only::RtGather => "rt_gather",
                };
                return Some(key.to_owned());
            }
        };
        let key = match field {
            Field::FpsCap => "fps_cap",
            Field::Present => "present",
            Field::Internal => "internal_resolution",
            Field::Upscaler => "upscaler",
            Field::RenderScale => "render_scale",
            Field::Fsr4Model => "fsr4_model",
            Field::DlssModel => "dlss_model",
            Field::RayReconstruction => "ray_reconstruction",
            Field::MaxRayTracing => "max_ray_tracing",
            Field::FrameGeneration => "frame_generation",
            Field::FrameMaker => "frame_maker",
            Field::SharpHud => "sharp_hud",
            Field::NeuralRendering => "neural_rendering",
            Field::Neural(knob) => knob.key(),
            Field::FineHair => "fine_hair",
            Field::Reflex => "reflex",
            Field::SpeedLimiter => "speed_limiter",
            Field::Rumble => "rumble",
            Field::TriggerRumble => "xbox_trigger_rumble",
            Field::HdrOutput => "hdr",
            Field::Hdr(knob) => knob.key(),
            Field::Speed(knob) => knob.key(),
            Field::PerfOverlay => "perf_overlay",
            Field::OverlayCorner => "overlay_corner",
            Field::CounterSize => "counter_size",
            Field::OverlayScale => "overlay_scale",
            Field::Language => "language",
            Field::InterfaceLanguage => "interface_language",
            Field::Subtitles => "subtitles",
            Field::AntiLag => "anti_lag",
            Field::FirstPerson => "first_person",
            Field::FirstPersonFov => "first_person_fov",
            Field::ThirdPersonFov => "third_person_fov",
            Field::TextureDetail => "texture_detail",
            Field::LowVideoMemory => "low_video_memory",
            Field::GrassDistance => "grass_distance",
            Field::WorldDistances => "small_console_distances",
            Field::Profile => "console_profile",
            Field::Effect(effect) => effect.key(),
            Field::Title(index) => {
                let knob = &KNOBS[index];
                return knob.state.adjustable().then(|| format!("title.{}", knob.key));
            }
            // The levels of the title below it, together.
            Field::Preset => return None,
        };
        Some(key.to_owned())
    }

    pub fn section(self) -> Section {
        match self {
            Item::Row(field) => match field {
                Field::FpsCap | Field::Present | Field::Internal => Section::Display,
                Field::Upscaler | Field::RenderScale | Field::Fsr4Model | Field::AntiLag => Section::Upscaler,
                Field::DlssModel
                | Field::RayReconstruction
                | Field::MaxRayTracing
                | Field::FrameGeneration
                | Field::FrameMaker
                | Field::SharpHud
                | Field::NeuralRendering
                | Field::Neural(_)
                | Field::FineHair
                | Field::Reflex => Section::Nvidia,
                Field::HdrOutput | Field::Hdr(_) => Section::Hdr,
                Field::Profile
                | Field::Preset
                | Field::LowVideoMemory
                | Field::TextureDetail
                | Field::GrassDistance
                | Field::WorldDistances
                | Field::Speed(_) => Section::Graphics,
                Field::Title(index) => match Page::of(&KNOBS[index]) {
                    Page::Graphics => Section::Graphics,
                    Page::Advanced | Page::Unsupported => Section::Advanced,
                },
                Field::Effect(_) => Section::Effects,
                Field::PerfOverlay | Field::OverlayCorner | Field::CounterSize | Field::OverlayScale | Field::InterfaceLanguage => Section::Overlay,
                Field::Language | Field::Subtitles | Field::FirstPerson | Field::FirstPersonFov | Field::ThirdPersonFov | Field::SpeedLimiter | Field::Rumble | Field::TriggerRumble => Section::Game,
            },
            Item::Only(only) => match only {
                Only::WideOutput => Section::Display,
                Only::Streamline => Section::Nvidia,
                Only::Fsr4Folder => Section::Upscaler,
                Only::HiddenAchievements => Section::Game,
                Only::Threads => Section::Preparation,
                Only::CopyQueue | Only::EarlySubmit | Only::RecordersPriority | Only::RenderPriority | Only::RtGather => Section::Tests,
            },
            Item::Fix(_) => Section::Fixes,
        }
    }

    /// The heading it is listed under within its section.
    pub fn group(self) -> Option<&'static str> {
        match self {
            Item::Row(Field::Effect(_)) => None,
            Item::Row(field) => order::group_of(field).map(|group| group.name().english()),
            _ => None,
        }
    }

    /// The value it has in `settings`, as the file writes it.
    pub fn value(self, settings: &Settings) -> String {
        let field = match self {
            Item::Row(field) => field,
            Item::Fix(fix) => return on_off(settings.fixes.on(fix)),
            Item::Only(only) => {
                return match only {
                    Only::WideOutput => settings.wide.key().to_owned(),
                    Only::Streamline => on_off(settings.streamline),
                    Only::Fsr4Folder if settings.fsr4_dll_dir.is_empty() => String::new(),
                    // Quoted, so a `#` or an edge space stays part of the path.
                    Only::Fsr4Folder => format!("\"{}\"", settings.fsr4_dll_dir),
                    Only::HiddenAchievements => on_off(settings.show_hidden_achievements),
                    Only::Threads => settings.conversion_threads.map_or_else(|| AUTO.to_owned(), |n| n.to_string()),
                    Only::CopyQueue => settings.copy_queue.key().to_owned(),
                    Only::EarlySubmit => on_off(settings.early_submit),
                    Only::RecordersPriority => on_off(settings.recorders_priority),
                    Only::RenderPriority => on_off(settings.render_priority),
                    Only::RtGather => on_off(settings.rt_gather),
                };
            }
        };
        if settings.undecided.has(field) {
            return FIRST_START.to_owned();
        }
        let key = match field {
            Field::FpsCap => return settings.fps_cap.key(),
            Field::Present => settings.present.key(),
            Field::Internal => settings.internal.key(),
            Field::Upscaler => settings.upscaler.key(),
            Field::RenderScale => return settings.render_scale.to_string(),
            Field::Fsr4Model => settings.fsr4_model.key(),
            Field::DlssModel => settings.dlss_model.key(),
            Field::RayReconstruction => settings.ray_reconstruction.key(),
            Field::MaxRayTracing => return on_off(settings.max_ray_tracing),
            Field::FrameGeneration => settings.frame_generation.key(),
            Field::FrameMaker => settings.frame_maker.key(),
            Field::SharpHud => return on_off(settings.sharp_hud),
            Field::NeuralRendering => return on_off(settings.neural_rendering),
            Field::Neural(knob) => return settings.neural_look.get(knob).to_string(),
            Field::FineHair => return on_off(settings.fine_hair),
            Field::Reflex => settings.reflex.key(),
            Field::SpeedLimiter => return on_off(settings.speed_limiter),
            Field::Rumble => return settings.rumble.to_string(),
            Field::TriggerRumble => settings.trigger_rumble.key(),
            Field::HdrOutput => return on_off(settings.hdr),
            Field::Hdr(knob) => return knob.written(settings.hdr_look.get(knob)),
            Field::Speed(knob) => settings.speed.choice(knob).0,
            Field::PerfOverlay => settings.perf_overlay.key(),
            Field::OverlayCorner => settings.overlay_corner.key(),
            Field::CounterSize => settings.counter_size.key(),
            Field::OverlayScale => return settings.overlay_scale.to_string(),
            Field::Language => settings.language.key(),
            Field::InterfaceLanguage => settings.interface_language.code(),
            Field::Subtitles => return on_off(settings.subtitles),
            Field::AntiLag => return on_off(settings.anti_lag),
            Field::FirstPerson => return on_off(settings.first_person),
            Field::FirstPersonFov => settings.first_person_fov.key(),
            Field::ThirdPersonFov => settings.third_person_fov.key(),
            Field::TextureDetail => settings.texture_detail.key(),
            Field::LowVideoMemory => return on_off(settings.low_video_memory),
            Field::GrassDistance => settings.distances.grass.key(),
            Field::WorldDistances => settings.distances.world.key(),
            Field::Profile => settings.console_profile.map_or(NONE, Profile::key),
            Field::Effect(effect) => return on_off(settings.effects.on(effect)),
            Field::Title(index) => {
                let chosen = settings.title[index].and_then(|choice| KNOBS[index].kind.file_value(choice));
                return chosen.unwrap_or_else(|| TITLE_OWN.to_owned());
            }
            Field::Preset => "",
        };
        key.to_owned()
    }

    /// Takes the file's `value`; `None`: it cannot have that.
    pub fn set(self, settings: &mut Settings, value: &str) -> Option<()> {
        match self {
            Item::Fix(fix) => settings.fixes.set(fix, switch(value)?),
            Item::Only(only) => match only {
                Only::WideOutput => settings.wide = WideOutput::parse(value).ok()?,
                Only::Streamline => settings.streamline = switch(value)?,
                // Everything after `=`, the quotes taken off.
                Only::Fsr4Folder => settings.fsr4_dll_dir = value.trim_matches('"').to_owned(),
                Only::HiddenAchievements => settings.show_hidden_achievements = switch(value)?,
                Only::Threads if value == AUTO => settings.conversion_threads = None,
                Only::Threads => {
                    settings.conversion_threads = Some(value.parse().ok().filter(|n| (1..=MAX_CONVERSION_THREADS).contains(n))?);
                }
                Only::CopyQueue => settings.copy_queue = CopyRoute::ALL.into_iter().find(|route| route.key() == value)?,
                Only::EarlySubmit => settings.early_submit = switch(value)?,
                Only::RecordersPriority => settings.recorders_priority = switch(value)?,
                Only::RenderPriority => settings.render_priority = switch(value)?,
                Only::RtGather => settings.rt_gather = switch(value)?,
            },
            Item::Row(field) => match field {
                _ if value == FIRST_START && Undecided::covers(field) => settings.undecided.insert(field),
                Field::FpsCap => settings.fps_cap = FpsCap::parse(value)?,
                // The removed FSR 1 reads as native (an older file keeps loading).
                Field::Upscaler if value == "fsr1" => settings.upscaler = Upscaler::Native,
                Field::Title(index) if value == TITLE_OWN => settings.title[index] = None,
                Field::Title(index) => settings.title[index] = Some(KNOBS[index].kind.parse(value)?),
                // The name alone: the levels have lines of their own.
                Field::Profile if value == NONE => settings.console_profile = None,
                Field::Profile => settings.console_profile = Some(Profile::ALL.into_iter().find(|profile| profile.key() == value)?),
                // Its one model, before there were three.
                Field::RayReconstruction if value == "on" => settings.ray_reconstruction = RayReconstruction::F,
                // Any number in their range, not the steps of the menu alone.
                Field::Hdr(knob) => settings.hdr_look.set(knob, knob.parse(value)?),
                Field::Neural(knob) => settings.neural_look.set(knob, knob.parse(value)?),
                Field::RenderScale | Field::Rumble => {
                    let percent = value.trim_end_matches('%').trim();
                    *settings = self.choice(settings, field, percent)?;
                }
                _ => *settings = self.choice(settings, field, value)?,
            },
        }
        Some(())
    }

    /// `settings` with the choice of the menu's row that the file calls `value`.
    fn choice(self, settings: &Settings, field: Field, value: &str) -> Option<Settings> {
        settings.choices(field).into_iter().find(|choice| self.value(choice) == value)
    }

    /// Whether the line stands in the file. One for tests does not unless it
    /// is set: that it is absent is its default.
    pub fn is_set(self, settings: &Settings) -> bool {
        self.section() != Section::Tests || self.value(settings) != self.value(&Settings::default())
    }

    /// Its name and what it does, then what else there is to know.
    fn about(self) -> Vec<String> {
        let named = |name: &str, words: &str| format!("{name}: {words}");
        let field = match self {
            Item::Row(field) => field,
            Item::Fix(fix) => {
                let mut lines: Vec<String> = fix.about().iter().map(|&line| line.to_owned()).collect();
                lines[0] = named(fix.label(), &lines[0]);
                return lines;
            }
            Item::Only(only) => {
                let lines: &[&str] = match only {
                    Only::WideOutput => &[
                        "Wide screen: Unfinished. A picture for a screen wider than 16:9, or a size of your own, in place of internal_resolution",
                        "Title cards and videos are not adapted. A picture wider than 4096 needs an upscaler",
                    ],
                    Only::Streamline => &["Streamline: NVIDIA's library behind DLSS, frame generation and Reflex. off loads nothing of NVIDIA's"],
                    Only::Fsr4Folder => &[
                        "FSR 4 folder: The folder with FSR 4 DLLs of your own. Empty: the official ones beside the program",
                        "If a DLL is missing there the game stops and names it",
                    ],
                    Only::HiddenAchievements => {
                        &["Hidden achievements: Their name and what to do before they are unlocked. They tell some of the story"]
                    }
                    Only::Threads => return vec![named(THREADS.0, THREADS.1), "Fewer also take longer".to_owned()],
                    Only::CopyQueue => &[
                        "Where the copies to the graphics card run. For a comparison under vkd3d-proton",
                        "own: a queue of their own. direct: the queue of the game's drawing. auto: own, unless the system says it is shared",
                    ],
                    Only::EarlySubmit => &["A trial, not measured yet: a finished list of the game's drawing goes to the graphics card at once"],
                    Only::RecordersPriority => &["The threads that record the game's drawing run at the priority of its other workers"],
                    Only::RenderPriority => &["The game's render thread runs at the priority of its other workers"],
                    Only::RtGather => &["EngineHook gathers the objects for ray tracing, in place of the game"],
                };
                return lines.iter().map(|&line| line.to_owned()).collect();
            }
        };
        let name = layout::label_in(field, Text::english);
        // The menu's help is of the row's value, or of the menu it stands in.
        let words = match field {
            Field::Upscaler => "How the picture gets to the output size",
            Field::InterfaceLanguage => "Language of the settings menu in the game and of the launcher. Never taken from Windows",
            Field::Profile => "The console whose graphics were chosen last. Only the name the menu shows: the lines below are what counts",
            _ => layout::help_in(field, Text::english),
        };
        let more: &[&str] = match field {
            Field::FpsCap => &["auto stays a little under the monitor's rate"],
            Field::Fsr4Model => &["int8-lite has fewer passes and takes less time on the graphics card"],
            Field::AntiLag => &["Without it in the driver the game runs as with off"],
            Field::TextureDetail => &["In percent of the game's own detail"],
            Field::LowVideoMemory => &[
                "The first start turns it on for a graphics card of its own with 8 GB or less, and writes that here",
                "It asks Low of title.local_light_maps and title.planar_reflections while their lines say title",
            ],
            Field::GrassDistance => &["series-s is the game's own number for Xbox Series S, between lies in the middle"],
            Field::WorldDistances => &["series-s is the game's own number for Xbox Series S"],
            Field::RayReconstruction => &["Its model: f is DLSS 4.5, e and d are DLSS 4. With DLSS alone"],
            Field::MaxRayTracing => &["With DLSS and Ray Reconstruction, which then has to stay on"],
            Field::FrameGeneration => &["Frames shown for each the game draws, with DLSS or FSR 4. fps_cap counts the game's own"],
            Field::FrameMaker => &["nvidia: DLSS, RTX 40 and 50. sm86: DLSSG SM86. xemfg: MFG Unlocker with Intel XeSS frames"],
            Field::Neural(_) => &["In percent, 100 is NVIDIA's own"],
            Field::FirstPerson => &["The key is FirstPerson in enginehook-keys.ini"],
            Field::FirstPersonFov | Field::ThirdPersonFov => &["In degrees across a 16:9 picture"],
            Field::Language | Field::Subtitles => &["This wins over what a save remembers"],
            _ => &[],
        };
        let mut lines = vec![named(name, words)];
        lines.extend(layout::cost_in(field, Text::english).map(str::to_owned));
        lines.extend(more.iter().map(|&line| line.to_owned()));
        if let Field::Title(index) = field {
            let knob = &KNOBS[index];
            if let State::Unseen(why) = knob.state {
                lines.push(why.english().to_owned());
            }
            lines.extend(knob.risk.map(|why| format!("Risk: {}", why.english())));
        }
        lines
    }

    /// What one of the values means, where its name does not say it.
    fn meaning(field: Field, choice: &Settings) -> Option<Text> {
        Some(match field {
            Field::Present => match choice.present {
                PresentMode::TearingVrr => t::F10_PRESENT_WITHOUT_VSYNC,
                PresentMode::Vsync => t::F10_PRESENT_VSYNC,
            },
            Field::Upscaler => choice.upscaler.about(),
            Field::RenderScale => match choice.render_scale {
                77 => t::F10_SCALE_77,
                67 => t::F10_SCALE_67,
                59 => t::F10_SCALE_59,
                50 => t::F10_SCALE_50,
                _ => t::F10_SCALE_NATIVE,
            },
            _ => return None,
        })
    }

    /// The values it can have, as the file takes them. Not every one where
    /// numbers go on: [`Item::values`] says that in words.
    pub fn list(self) -> Vec<String> {
        let default = Settings::default();
        let names = |all: &[&str]| all.iter().map(|&name| name.to_owned()).collect();
        match self {
            Item::Fix(_) => names(&["on", "off"]),
            Item::Only(only) => match only {
                Only::WideOutput => names(&WideOutput::ALL.map(WideOutput::key)),
                Only::CopyQueue => names(&CopyRoute::ALL.map(CopyRoute::key)),
                Only::Threads => names(&[AUTO]),
                Only::Fsr4Folder => Vec::new(),
                Only::Streamline
                | Only::HiddenAchievements
                | Only::EarlySubmit
                | Only::RecordersPriority
                | Only::RenderPriority
                | Only::RtGather => names(&["on", "off"]),
            },
            Item::Row(Field::FpsCap) => names(&["auto", "uncapped"]),
            Item::Row(Field::Profile) => std::iter::once(NONE).chain(Profile::OFFERED.map(Profile::key)).map(str::to_owned).collect(),
            Item::Row(Field::Title(index)) => {
                let kind = KNOBS[index].kind;
                // With the notes of the menu, such as "2 (beyond)": the parser takes them.
                let labels = (0..kind.count()).filter_map(|choice| kind.label(choice as u8)).map(str::to_ascii_lowercase);
                std::iter::once(TITLE_OWN.to_owned()).chain(labels).collect()
            }
            Item::Row(field) => {
                let mut list: Vec<String> = default.choices(field).iter().map(|choice| self.value(choice)).collect();
                if list == ["off", "on"] {
                    list.reverse();
                }
                list.extend(Undecided::covers(field).then(|| FIRST_START.to_owned()));
                list
            }
        }
    }

    /// The values it can have, in words.
    pub fn allowed(self) -> String {
        let list = self.list().join(", ");
        match self {
            Item::Row(Field::FpsCap) => format!("{list}, or a number from 20 to 1000 with up to three decimals; 60 is usual"),
            Item::Only(Only::Threads) => format!("{list}, or a number from 1 to {MAX_CONVERSION_THREADS}; 4 to 16 is usual. More than the PC has count as all"),
            Item::Only(Only::Fsr4Folder) => "a folder in double quotes, or nothing".to_owned(),
            Item::Only(Only::WideOutput) => format!("{list}, or a size of your own, WIDTHxHEIGHT in even numbers from 640x360 to 7680x2880"),
            Item::Row(Field::Hdr(HdrKnob::ToneMapper | HdrKnob::Gamut)) => list,
            Item::Row(Field::Hdr(_) | Field::Neural(_)) => format!("{list}, or a number in between"),
            _ => list,
        }
    }

    /// The lines about its values.
    fn values(self) -> Vec<String> {
        let mut lines = vec![format!("Values: {}", self.allowed())];
        if let Item::Row(field) = self {
            let choices = Settings::default().choices(field);
            let told = choices.iter().filter_map(|choice| Some(format!("  {}: {}", self.value(choice), Self::meaning(field, choice)?.english())));
            lines.extend(told);
            if Undecided::covers(field) {
                lines.push(format!("  {FIRST_START}: the game chooses at its next start, by the monitor and the graphics card"));
            }
            if let Field::Title(index) = field {
                lines.extend(Self::left_out(KNOBS[index].kind));
            }
            if matches!(field, Field::Title(index) if self.beyond(index)) {
                lines.push("  (beyond): outside the range of the game's own menu".to_owned());
            }
        }
        lines
    }

    /// The levels that are no value of their own, with the one that does the same.
    fn left_out(kind: Kind) -> impl Iterator<Item = String> {
        let levels = knobs::LEVELS.iter().filter(move |level| kind.is_level() && !(0..kind.count()).any(|at| kind.label(at as u8) == Some(**level)));
        levels.filter_map(move |level| Some(format!("  {}: the same as {}", level.to_ascii_lowercase(), kind.file_value(kind.parse(level)?)?)))
    }

    fn beyond(self, index: usize) -> bool {
        matches!(KNOBS[index].kind, Kind::Choices(list) if list.iter().any(|choice| choice.label.ends_with("(beyond)")))
    }

    /// The line about its default and about when a change counts.
    fn default_and_when(self) -> String {
        let value = self.value(&Settings::default());
        let default = match self {
            Item::Row(Field::Title(index)) => {
                let kind = KNOBS[index].kind;
                let own = in_force(index, None).and_then(|bits| kind.file_value(kind.choice_of_bits(bits)?));
                own.map_or_else(|| value.clone(), |own| format!("{value}, which is {own}"))
            }
            Item::Only(Only::Fsr4Folder) => "empty".to_owned(),
            _ => value,
        };
        let applies = match self {
            // A name: nothing follows from it.
            Item::Row(Field::Profile) => return format!("Default: {default}"),
            Item::Row(field) => field.applies(),
            Item::Only(_) | Item::Fix(_) => Applies::NextLaunch,
        };
        let when = match applies {
            Applies::Now => t::F10_APPLIES_NOW,
            Applies::TitleReset => t::F10_APPLIES_PAUSE,
            Applies::NextLaunch => t::F10_APPLIES_NEXT_START,
            Applies::NotWired => t::F10_APPLIES_NOT_USED,
        };
        format!("Default: {default}. {}", when.english())
    }

    /// One or two values to copy, none the default.
    pub fn examples(self) -> Vec<String> {
        let words = |all: &[&str]| all.iter().map(|&value| value.to_owned()).collect();
        match self {
            Item::Row(Field::FpsCap) => words(&["auto", "120"]),
            Item::Row(Field::Internal) => words(&["2160p", FIRST_START]),
            Item::Row(Field::Upscaler) => words(&["fsr", FIRST_START]),
            Item::Row(Field::Language | Field::InterfaceLanguage) => words(&["it"]),
            Item::Row(Field::PerfOverlay) => words(&["compact", "off"]),
            Item::Only(Only::WideOutput) => words(&["3440x1440"]),
            Item::Only(Only::Fsr4Folder) => words(&[r#""D:\FSR 4""#]),
            Item::Only(Only::Threads) => words(&["4"]),
            Item::Row(Field::Title(index)) => {
                // The nearest to the title's own, the lower one first.
                let kind = KNOBS[index].kind;
                let own = in_force(index, None).and_then(|bits| kind.choice_of_bits(bits));
                let mut others: Vec<u8> = (0..kind.count() as u8).filter(|choice| Some(*choice) != own).collect();
                others.sort_by_key(|choice| choice.abs_diff(own.unwrap_or(knobs::MAX_LEVEL)));
                others.first().and_then(|choice| kind.file_value(*choice)).into_iter().collect()
            }
            _ => {
                let default = self.value(&Settings::default());
                self.list().into_iter().filter(|value| *value != default && value != FIRST_START).take(1).collect()
            }
        }
    }

    /// Every comment line above it.
    pub fn comment(self) -> Vec<String> {
        let mut lines = self.about();
        lines.extend(self.values());
        lines.push(self.default_and_when());
        lines
    }
}
