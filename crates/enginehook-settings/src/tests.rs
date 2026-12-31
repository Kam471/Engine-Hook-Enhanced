use crate::file::{self, FileError};
use crate::hub;
use crate::input::{Key, from_vk, vk};
use crate::knobs::{self, KNOB_COUNT, KNOBS, Store, TitleRequest};
use crate::layout;
use crate::menu::{Action, Row, Tab};
use crate::model::{
    Applies, Field, FirstPersonFov, FpsCap, InternalResolution, PerfOverlay, PresentMode, RENDER_SCALES, Settings,
    Upscaler,
};

mod counter;
mod own_keys;
mod presets;
mod title_rows;

/// The hub is one global: its tests run one at a time.
pub(crate) static HUB_TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn the_file_round_trips() {
    let mut settings = Settings::default();
    settings.fps_cap = FpsCap::whole(120);
    settings.present = PresentMode::Vsync;
    settings.internal = InternalResolution::P2160;
    settings.perf_overlay = PerfOverlay::Full;
    settings.overlay_corner = crate::hud::Corner::BottomRight;
    settings.counter_size = crate::hud::Size::Small;
    settings.overlay_scale = 3;
    settings.upscaler = Upscaler::Temporal;
    settings.render_scale = 59;
    settings.title[1] = Some(3);
    settings.title[knobs::by_key("hair").unwrap()] = Some(0);
    settings.title[knobs::by_key("draw_distance").unwrap()] = Some(4);
    settings.title[knobs::by_key("vehicle_detail_bias").unwrap()] = Some(0);
    settings.title[knobs::by_key("motion_blur").unwrap()] = Some(1);
    let text = file::render(&settings);
    assert_eq!(file::parse(&text), Ok(settings));
    assert!(text.contains("title.sun_cascades = ultra"));
    assert!(text.contains("title.draw_distance = 1.5"));
    assert!(text.contains("title.vehicle_detail_bias = -1"));
    assert!(text.contains("title.motion_blur = on"));
    assert!(matches!(file::parse("title.draw_distance = 7"), Err(FileError::BadValue { .. })));
    assert!(matches!(file::parse("title.motion_blur = high"), Err(FileError::BadValue { .. })));
}

#[test]
fn every_resolution_is_wide_16_9_and_survives_the_file() {
    for internal in InternalResolution::ALL {
        let (w, h) = internal.size();
        assert_eq!(w * 9, h * 16, "{}", internal.key());
        let settings = Settings { internal, upscaler: Upscaler::Temporal, ..Settings::default() };
        assert_eq!(file::parse(&file::render(&settings)), Ok(settings));
    }
}

#[test]
fn the_5k_output_is_only_there_with_an_upscaler() {
    use InternalResolution::{P1080, P2160, P2880};
    let at = |text: &str| file::parse(text).expect("a valid file");
    // A saved file without one starts at 4K and keeps the rest.
    for old in ["", "upscaler = native\n", "upscaler = fsr\nrender_scale = 100\n"] {
        let read = at(&format!("internal_resolution = 2880p\n{old}"));
        assert_eq!((read.internal, read.render_percent()), (P2160, 100), "{old}");
    }
    let five = at("internal_resolution = 2880p\nupscaler = fsr\nrender_scale = 50\n");
    assert_eq!((five.internal, five.render_size()), (P2880, (2560, 1440)));
    assert_eq!(at("internal_resolution = 2880p\nupscaler = rockstar\n").internal, P2880);
    // The menu passes over what cannot be drawn, both ways.
    for forward in [true, false] {
        for field in [Field::Upscaler, Field::RenderScale] {
            let mut now = five.clone();
            for _ in 0..8 {
                now.step(field, forward);
                assert!(now.internal == P2880 && now.render_percent() < 100, "{field:?}");
            }
        }
    }
    let mut native = Settings { internal: P2160, ..Settings::default() };
    for _ in 0..8 {
        native.step(Field::Internal, true);
        assert_ne!(native.internal, P2880);
    }
    let mut lowest = Settings { internal: P1080, ..Settings::default() };
    lowest.step(Field::Internal, false);
    assert_ne!(lowest.internal, P2880);
    // Del puts the upscaler off: the picture goes to 4K with it.
    let mut del = five.clone();
    del.reset(Field::Upscaler);
    assert_eq!((del.upscaler, del.internal), (Upscaler::Native, P2160));
}

#[test]
fn the_monitor_sets_the_largest_resolution_offered() {
    use InternalResolution::{P1080, P1440, P2160, P2880};
    let offered = InternalResolution::offered;
    assert_eq!(offered(Some((5120, 2880))), [P1080, P1440, P2160, P2880]);
    assert_eq!(offered(Some((3840, 2160))), [P1080, P1440, P2160]);
    assert_eq!(offered(Some((5120, 2160))), [P1080, P1440, P2160], "ultrawide: what fits its height");
    // 4K on every monitor: players with a 4K television as their second one missed it.
    for smaller in [(3440, 1440), (2560, 1440), (1366, 768)] {
        assert_eq!(offered(Some(smaller)), [P1080, P1440, P2160], "{smaller:?}");
    }
    assert_eq!(offered(None), [P1080, P1440, P2160], "5K only on a monitor known to have it");
    // A file written for a larger monitor stays valid.
    assert_eq!(file::parse("internal_resolution = 2880p\nupscaler = fsr").expect("5K").output_size(), (5120, 2880));
}

#[test]
fn defaults_keep_the_title_levels_and_cap_at_60() {
    let settings = Settings::default();
    assert_eq!(settings.fps_cap, FpsCap::whole(60));
    assert_eq!(settings.present, PresentMode::TearingVrr);
    assert_eq!(settings.internal, InternalResolution::P1440);
    assert!(settings.title.iter().all(Option::is_none));
    assert!(TitleRequest::of(&settings.title).is_empty());
    assert_eq!(file::parse("# nothing\n\n"), Ok(settings));
}

#[test]
fn a_wrong_line_is_refused_by_name() {
    assert_eq!(file::parse("fps_cap 60"), Err(FileError::Syntax { line: 1 }));
    assert!(matches!(file::parse("\nfps_cap = 5"), Err(FileError::BadValue { line: 2, .. })));
    assert!(matches!(file::parse("title.hair = custom"), Err(FileError::BadValue { .. })));
    assert!(matches!(file::parse("overlay_scale = 9"), Err(FileError::BadValue { .. })));
    assert!(matches!(file::parse("fps_cap = 60\nfps_cap = 30"), Err(FileError::Repeated { line: 2, .. })));
    assert_eq!(file::parse("title.hair = High # comment").map(|s| s.title[3]), Ok(Some(2)));
    assert!(matches!(file::parse("upscaler = xess"), Err(FileError::BadValue { .. })));
    assert!(matches!(file::parse("render_scale = 33"), Err(FileError::BadValue { .. })));
    // An older file's removed FSR 1 entries still load: FSR 1 reads as native.
    assert_eq!(file::parse("upscaler = fsr1\nsharpness = 50").map(|s| s.upscaler), Ok(Upscaler::Native));
    assert_eq!(file::parse("upscaler = fsr1\nrender_scale = 59").map(|s| s.render_percent()), Ok(100));
    assert_eq!(file::parse("render_scale = 67%").map(|s| s.render_scale), Ok(67));
    // A byte order mark and CRLF line ends (Notepad) still load.
    assert_eq!(file::parse("\u{feff}fps_cap = 120\r\nsubtitles = off\r\n").map(|s| (s.fps_cap, s.subtitles)), Ok((FpsCap::whole(120), false)));
}

#[test]
fn the_render_scale_applies_under_fsr4_only() {
    let mut settings = Settings::default();
    assert_eq!(settings.upscaler, Upscaler::Native);
    assert_eq!(settings.render_percent(), 100, "native forces 100 %");
    settings.upscaler = Upscaler::Temporal;
    assert_eq!(settings.render_percent(), 67);
    assert_eq!(RENDER_SCALES[0], 100);
    assert!(RENDER_SCALES.contains(&Settings::default().render_scale));
    assert_eq!(Field::Upscaler.applies(), Applies::TitleReset);
    assert_eq!(Field::RenderScale.applies(), Applies::TitleReset);
    assert_eq!(Field::Internal.applies(), Applies::TitleReset, "one choice with the upscaler");
}

#[test]
fn the_display_tab_lists_its_rows_from_one_table() {
    let rows = Tab::Display.own_rows();
    let mut shown: Vec<_> = rows.iter().map(|f| Row::Set(*f)).collect();
    shown.push(Row::Button(Action::WindowMode));
    assert_eq!(Tab::Display.rows(false), shown);
    for field in rows {
        assert_ne!(layout::label_text(*field), "?");
        assert_ne!(layout::value_text(&Settings::default(), *field), "?");
    }
    assert!(rows.contains(&Field::Upscaler) && rows.contains(&Field::RenderScale));
    let mut settings = Settings::default();
    for &percent in &RENDER_SCALES {
        settings.upscaler = Upscaler::Temporal;
        settings.render_scale = percent;
        assert_ne!(layout::value_text(&settings, Field::RenderScale), "?");
    }
}

#[test]
fn the_file_saves_whole_and_a_missing_one_is_the_defaults() {
    let dir = std::env::temp_dir().join(format!("enginehook-settings-test-{}", std::process::id()));
    let path = dir.join(file::FILE_NAME);
    let _ = std::fs::remove_file(&path);
    assert_eq!(file::load(&path), Ok(Settings::default()));
    let mut settings = Settings::default();
    settings.fps_cap = FpsCap::Uncapped;
    file::save(&path, &settings).unwrap();
    assert_eq!(file::load(&path), Ok(settings));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_key_of_another_version_is_reported_and_outlives_every_save() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let dir = std::env::temp_dir().join(format!("enginehook-settings-unknown-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(file::FILE_NAME);
    let lines = ["speed = \"a # b\" # mine", "title.nothing = low", "speed = 2"];
    std::fs::write(&path, format!("{}\nfps_cap = 120\n{}\n{}\n", lines[0], lines[1], lines[2])).unwrap();
    hub::forget_for_test();
    let (settings, refused) = hub::init(path.clone());
    assert_eq!((settings.fps_cap, refused), (FpsCap::whole(120), None), "the known keys hold");
    // The file lacked nearly every setting: it is written again before it is read.
    let text = std::fs::read_to_string(&path).unwrap();
    let place = |line: &str| text.lines().position(|l| l == line).unwrap() + 1;
    let unknown: Vec<_> = hub::take_unused().1.into_iter().map(|u| (u.line, u.key)).collect();
    assert_eq!(unknown, [(place(lines[0]), "speed".to_owned()), (place(lines[1]), "title.nothing".to_owned()), (place(lines[2]), "speed".to_owned())]);
    for _ in 0..2 {
        assert!(hub::key(crate::input::vk::F9, false, false), "saves");
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\nfps_cap = 120\n"));
        assert!(text.ends_with(&format!("{}\n", lines.join("\n"))), "{text}");
        assert_eq!(text.matches("does not know").count(), 1);
    }
    hub::forget_for_test();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_save_keeps_a_refused_file_beside_the_new_one() {
    let dir = std::env::temp_dir().join(format!("enginehook-settings-refused-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(file::FILE_NAME);
    for n in 1..=2 {
        let text = [b"fps_cap = 120\n# \xff ", format!("{n}\n").as_bytes()].concat();
        std::fs::write(&path, &text).unwrap();
        assert!(matches!(file::load(&path), Err(FileError::Io(_))));
        file::save(&path, &Settings::default()).unwrap();
        assert_eq!(file::load(&path), Ok(Settings::default()));
        assert_eq!(std::fs::read(path.with_extension(format!("ini.old{n}"))).unwrap(), text);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn keys_map_from_virtual_keys() {
    assert_eq!(from_vk(vk::TAB, false), Some(Key::NextTab));
    assert_eq!(from_vk(vk::TAB, true), Some(Key::PreviousTab));
    assert_eq!(from_vk(vk::DELETE, false), Some(Key::Reset));
    assert_eq!(from_vk(0x41, false), None);
}

#[test]
fn the_hub_takes_f_keys_and_menu_keys_only() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    hub::reset_for_test(Settings { perf_overlay: PerfOverlay::Off, ..Settings::default() });
    assert!(!hub::visible());
    assert!(!hub::present_vsync(), "tearing + VRR is the default present");
    assert!(!hub::key(vk::DOWN, false, false), "menu closed: the title's key");
    assert!(hub::key(vk::F9, false, false));
    assert!(hub::visible(), "the counter");
    assert!(hub::key(vk::F9, false, true), "a repeat is taken but does not cycle");
    assert_eq!(hub::settings().perf_overlay, PerfOverlay::Fps);
    assert_eq!(hub::counter().0, PerfOverlay::Fps, "what the counter's worker reads");
    assert!(hub::key(vk::F10, false, false));
    assert!(hub::wants_title_levels());
    assert!(hub::hides_polled_key(0x41), "menu open: the title polls nothing");
    hub::show_for_test(Field::Preset);
    assert!(hub::key(vk::RIGHT, false, false), "menu open: ours (the row of all levels)");
    assert!(hub::title_request_waiting());
    let live = hub::take_title_request().expect("the live levels first");
    assert!(!live.stores.is_empty() && live.stores.iter().all(|s| !s.deferred && KNOBS.iter().any(|k| k.offset == s.offset && k.kind.bits(k.kind.at_level(0)) == Some(s.value))));
    assert!(hub::title_request_waiting(), "the deferred levels wait for a later update");
    let deferred = hub::take_title_request().expect("then the deferred ones");
    assert!(deferred.stores.iter().all(|s| s.deferred));
    assert_eq!(deferred.stores[0], Store { offset: KNOBS[0].offset, value: 0, width: 4, deferred: true });
    assert!(!hub::title_request_waiting());
    assert!(!hub::key(0x41, false, false), "not a menu key");
    assert!(hub::key(vk::ESCAPE, false, false));
    assert!(!hub::wants_title_levels());
    assert!(!hub::hides_polled_key(0x41) && hub::hides_polled_key(0x79));
    let seen = hub::counter().3;
    hub::key(vk::F9, false, false);
    assert!((hub::counter().0, hub::panel()) == (PerfOverlay::Compact, false) && hub::counter().3 != seen);
    hub::key(vk::F9, false, false);
    assert!(hub::panel(), "the detailed panel");
    hub::key(vk::F9, false, false);
    assert!(!hub::visible(), "off after full");
    // A level set and given back before the title's update took it: the
    // older request is dropped, never applied.
    assert!(hub::key(vk::F10, false, false));
    hub::show_for_test(Field::Preset);
    assert!(hub::key(vk::RIGHT, false, false), "preset from Low to Medium");
    assert!(hub::title_request_waiting());
    assert!(hub::key(vk::LEFT, false, false), "back to Low");
    assert!(hub::key(vk::LEFT, false, false), "back to the title's own");
    assert!(!hub::title_request_waiting());
    assert_eq!(hub::take_title_request(), None);
    assert!(hub::key(vk::ESCAPE, false, false));
}

#[test]
fn native_draws_at_the_output_size_with_no_upscaling() {
    let settings = Settings { internal: InternalResolution::P1440, ..Settings::default() };
    assert_eq!(settings.upscaler, Upscaler::Native);
    assert_eq!(settings.output_size(), (2560, 1440));
    assert_eq!(settings.render_size(), (2560, 1440));
    assert_eq!(settings.scaling_summary(), "Render 2560x1440 -> Output 2560x1440 (native)");
}

#[test]
fn the_summary_says_from_what_to_what_the_image_is_scaled() {
    let mut settings = Settings::default();
    settings.internal = InternalResolution::P2160;
    // FSR 4: the scene at the AMD ratio of the output, truncated as the
    // title's render-size hook truncates it.
    settings.upscaler = Upscaler::Temporal;
    settings.render_scale = 67;
    assert_eq!(settings.scaling_summary(), "Render 2560x1440 -> Output 3840x2160 (FSR 4, 67 %)");
    settings.render_scale = 50;
    assert_eq!(settings.scaling_summary(), "Render 1920x1080 -> Output 3840x2160 (FSR 4, 50 %)");
    settings.render_scale = 100;
    assert_eq!(settings.scaling_summary(), "Render 3840x2160 -> Output 3840x2160 (FSR 4, 100 %)");
    // Native ignores the saved render scale.
    settings.upscaler = Upscaler::Native;
    assert_eq!(settings.scaling_summary(), "Render 3840x2160 -> Output 3840x2160 (native)");
}

#[test]
fn the_upscaler_and_resolution_labels_name_what_they_do() {
    assert_eq!(Upscaler::Native.label(), "Off (native)");
    assert_eq!(Upscaler::Temporal.label(), "FSR 4");
    for upscaler in Upscaler::ALL {
        assert!(!upscaler.label().contains("lite"));
    }
    assert_eq!(layout::label_text(Field::Internal), "Output resolution");
    assert_eq!(layout::label_text(Field::Upscaler), "Upscaler");
    assert_eq!(layout::label_text(Field::RenderScale), "Render scale");
}

#[test]
fn the_rockstar_upscaler_is_offered_off_by_default_at_the_titles_fixed_scale() {
    use crate::model::{ROCKSTAR_PERCENT, fsr4_scale};
    let mut settings = Settings::default();
    assert_eq!(settings.upscaler, Upscaler::Native, "native stays the default");
    assert_eq!(Upscaler::ALL, [Upscaler::Native, Upscaler::Rockstar, Upscaler::Temporal, Upscaler::Dlss]);
    settings.step(Field::Upscaler, true);
    assert_eq!(settings.upscaler, Upscaler::Rockstar);
    assert_eq!(layout::value_text(&settings, Field::Upscaler), "Rockstar (the game's)");
    // One level only: the title's own 2/3 immediate (0x3F2AAAAB), whatever
    // render scale the file holds for FSR 4.
    assert_eq!(fsr4_scale(ROCKSTAR_PERCENT).to_bits(), 0x3F2A_AAAB);
    settings.render_scale = 50;
    assert_eq!(settings.render_percent(), ROCKSTAR_PERCENT);
    assert_eq!(layout::value_text(&settings, Field::RenderScale), "67 % (the game's own)");
    assert!(settings.upscaler.scales() && !settings.upscaler.uses_render_scale());
    settings.internal = InternalResolution::P1440;
    assert_eq!(settings.render_size(), (1706, 960), "trunc(2/3 x 2560), trunc(2/3 x 1440)");
    assert_eq!(settings.scaling_summary(), "Render 1706x960 -> Output 2560x1440 (Rockstar TAA, 67 %)");
    assert_eq!(Field::Upscaler.applies(), Applies::TitleReset);
    // The file keeps it by key; Del puts native back.
    let text = file::render(&settings);
    assert!(text.contains("upscaler = rockstar"));
    assert_eq!(file::parse(&text).map(|s| s.upscaler), Ok(Upscaler::Rockstar));
    settings.reset(Field::Upscaler);
    assert_eq!(settings.upscaler, Upscaler::Native);
    // Every choice has a description that fits the menu line.
    for upscaler in Upscaler::ALL {
        settings.upscaler = upscaler;
        let about = layout::about_text(&settings, Field::Upscaler);
        assert!(!about.is_empty() && about.len() <= knobs::ABOUT_MAX, "{about}");
    }
    // The title's `fsrQuality` member chooses no upscaler's quality: it has no row.
    assert_eq!(knobs::joaat("fsrQuality"), 0x7cef_da56);
    assert!(KNOBS.iter().all(|k| k.hash != 0x7cef_da56));
}

#[test]
fn dlss_77_even_render_size_only_at_4k() {
    use crate::model::fsr4_render;
    use crate::nvidia::RayReconstruction;
    let mut settings = Settings { ray_reconstruction: RayReconstruction::E, ..Settings::default() };
    for internal in InternalResolution::ALL {
        settings.internal = internal;
        for upscaler in Upscaler::ALL {
            settings.upscaler = upscaler;
            for scale in RENDER_SCALES {
                settings.render_scale = scale;
                let output = internal.size();
                let expected = if (upscaler, output, scale) == (Upscaler::Dlss, (3840, 2160), 77) {
                    assert_eq!(settings.render_percent(), 77);
                    assert!(settings.scaling_summary().contains("2952x1660"));
                    (2952, 1660)
                } else {
                    fsr4_render(output, settings.render_percent())
                };
                assert_eq!(settings.render_size(), expected, "{internal:?} {upscaler:?} {scale}");
                assert_eq!(settings.ray_reconstruction, RayReconstruction::E);
            }
        }
    }
}

#[test]
fn fsr4_scales_are_amd_ratios_and_truncate_like_the_title() {
    use crate::model::{fsr4_render, fsr4_scale};
    assert_eq!(fsr4_scale(100), 1.0);
    assert_eq!(fsr4_scale(67).to_bits(), 0x3F2A_AAAB, "Quality = 1/1.5, the title's own 2/3 constant");
    assert_eq!(fsr4_scale(50), 0.5);
    assert_eq!(fsr4_render((3840, 2160), 67), (2560, 1440));
    assert_eq!(fsr4_render((2560, 1440), 67), (1706, 960));
    assert_eq!(fsr4_render((2560, 1440), 59), (1505, 847));
    assert_eq!(fsr4_render((2560, 1440), 77), (1969, 1107));
    assert_eq!(fsr4_render((2560, 1440), 100), (2560, 1440));
}

#[test]
fn the_fsr4_dll_folder_is_a_file_only_path() {
    assert_eq!(Settings::default().fsr4_dll_dir, "");
    let parsed = file::parse("fsr4_dll_dir = \"D:/mods/fsr4 lite\"").expect("a path");
    assert_eq!(parsed.fsr4_dll_dir, "D:/mods/fsr4 lite");
    let round = file::parse(&file::render(&parsed)).expect("round trip");
    assert_eq!(round, parsed);
    // A `#` inside quotes is part of the path; after them it is a comment.
    let hashed = file::parse("fsr4_dll_dir = \"D:/mods/#2 \" # note").expect("a quoted path");
    assert_eq!(hashed.fsr4_dll_dir, "D:/mods/#2 ");
    assert_eq!(file::parse(&file::render(&hashed)).expect("round trip"), hashed);
    assert_eq!(file::parse(&file::render(&Settings::default())).expect("defaults"), Settings::default());
}

#[test]
fn the_fsr4_model_is_a_menu_row_and_a_file_key() {
    use crate::model::Fsr4Model;
    assert_eq!(Settings::default().fsr4_model, Fsr4Model::Auto);
    assert!(Tab::Display.own_rows().contains(&Field::Fsr4Model));
    assert_eq!(Field::Fsr4Model.applies(), Applies::TitleReset);
    assert_eq!(layout::label_text(Field::Fsr4Model), "FSR 4 model");
    let mut settings = Settings::default();
    settings.step(Field::Fsr4Model, true);
    assert_eq!(settings.fsr4_model, Fsr4Model::Int8);
    settings.step(Field::Fsr4Model, true);
    assert_eq!(layout::value_text(&settings, Field::Fsr4Model), "INT8 Lite");
    assert_eq!(file::parse(&file::render(&settings)).expect("round trip").fsr4_model, Fsr4Model::Int8Lite);
    assert!(matches!(file::parse("fsr4_model = fp16"), Err(FileError::BadValue { .. })));
    settings.upscaler = Upscaler::Temporal;
    settings.internal = InternalResolution::P2160;
    assert_eq!(settings.scaling_summary(), "Render 2560x1440 -> Output 3840x2160 (FSR 4 INT8 Lite, 67 %)");
}

#[test]
fn language_maps_windows_locales_and_round_trips_the_file() {
    use crate::model::Language;
    assert_eq!(Language::from_locale("it-IT"), Language::Italian);
    assert_eq!(Language::from_locale("it-CH"), Language::Italian);
    assert_eq!(Language::from_locale("ru-RU"), Language::Russian);
    assert_eq!(Language::from_locale("pt-BR"), Language::PortugueseBrazil);
    assert_eq!(Language::from_locale("pt-PT"), Language::Portuguese);
    assert_eq!(Language::from_locale("es-ES"), Language::Spanish);
    assert_eq!(Language::from_locale("es-419"), Language::SpanishMexico);
    assert_eq!(Language::from_locale("zh-Hant-TW"), Language::ChineseTraditional);
    assert_eq!(Language::from_locale("zh-CN"), Language::ChineseSimplified);
    assert_eq!(Language::from_locale("nl-NL"), Language::English);
    assert_eq!(Language::Auto.resolve(Some("it-IT")).locale(), Some("it-IT"));
    assert_eq!(Language::Auto.resolve(None), Language::English);
    assert_eq!(Language::Russian.resolve(Some("it-IT")).locale(), Some("ru-RU"));
    for language in Language::ALL {
        assert_eq!(language.locale().is_none(), language == Language::Auto);
        let settings = Settings { language, ..Settings::default() };
        assert_eq!(file::parse(&file::render(&settings)).unwrap(), settings);
    }
    assert_eq!(Settings::default().language, Language::Auto);
    assert!(matches!(file::parse("language = klingon"), Err(FileError::BadValue { .. })));
    assert_eq!(Field::Language.applies(), Applies::NextLaunch);
    assert_eq!(Tab::Game.own_rows(), &[Field::Language, Field::Subtitles, Field::FirstPerson, Field::FirstPersonFov, Field::ThirdPersonFov, Field::SpeedLimiter, Field::Rumble, Field::TriggerRumble]);
    let mut settings = Settings::default();
    settings.step(Field::Language, true);
    assert_eq!(layout::value_text(&settings, Field::Language), "English");
    settings.reset(Field::Language);
    assert_eq!(settings.language, Language::Auto);
}

#[test]
fn the_title_codes_hash_to_the_profiles_values_and_subtitles_round_trip() {
    use crate::model::Language;
    // The title's own profiles: `it` on an Italian Windows, `ru` in a save.
    assert_eq!(Language::Italian.profile_hash(), Some(0x16e0_b732));
    assert_eq!(Language::Russian.profile_hash(), Some(0xcf07_9985));
    assert_eq!(Language::Auto.profile_hash(), None);
    // The keys of the title's language list, in its order, then the other
    // locales it maps to one of them.
    let keys = [
        0x0865_9ed8, 0x64cb_58da, 0xc15b_10c4, 0xa394_48f0, 0xaa17_6149, 0x16e0_b732, 0x0ffe_1db5, 0xbcc4_f740,
        0xcf07_9985, 0x1a5a_82da, 0xb451_36c5, 0x8cc4_21eb, 0x05eb_1317u32,
    ];
    let aliases = [(0x306b_aa1cu32, 0xb451_36c5u32), (0xc74b_7d3d, 0x1a5a_82da)];
    let mut chosen: Vec<u32> = Language::ALL.iter().filter_map(|l| l.profile_hash()).collect();
    for language in Language::ALL.into_iter().filter(|l| *l != Language::Auto) {
        // What the title makes of the locale answer: a key, else an alias,
        // else the part before the hyphen.
        // Its hash makes no difference between large and small letters.
        let locale = language.locale().expect("a locale").to_ascii_lowercase();
        let whole = crate::knobs::joaat(&locale);
        let part = crate::knobs::joaat(locale.split('-').next().unwrap_or_default());
        let answer = keys
            .into_iter()
            .find(|k| *k == whole)
            .or_else(|| aliases.iter().find(|a| a.0 == whole).map(|a| a.1))
            .or_else(|| keys.into_iter().find(|k| *k == part));
        assert_eq!(answer, language.profile_hash(), "{language:?}: both ways choose the same");
    }
    chosen.sort_unstable();
    chosen.dedup();
    let mut sorted = keys;
    sorted.sort_unstable();
    assert_eq!(chosen, sorted, "every language of the title is offered, and no other");
    assert_eq!(Language::Auto.resolve(Some("it-IT")).title_code(), Some("it"));
    assert!(Settings::default().subtitles);
    let settings = Settings { subtitles: false, ..Settings::default() };
    assert_eq!(file::parse(&file::render(&settings)).unwrap(), settings);
    assert!(!file::parse("subtitles = off").unwrap().subtitles);
    assert!(matches!(file::parse("subtitles = maybe"), Err(FileError::BadValue { .. })));
    assert_eq!(Field::Subtitles.applies(), Applies::NextLaunch);
    let mut settings = Settings::default();
    settings.step(Field::Subtitles, true);
    assert_eq!(layout::value_text(&settings, Field::Subtitles), "Off");
    settings.reset(Field::Subtitles);
    assert!(settings.subtitles);
}

#[test]
fn anti_lag_is_an_optional_next_launch_setting_off_by_default() {
    assert!(!Settings::default().anti_lag);
    assert_eq!(Field::AntiLag.applies(), Applies::NextLaunch);
    assert!(!Field::AntiLag.of_the_title());
    assert!(Tab::Display.own_rows().contains(&Field::AntiLag));
    let mut settings = Settings::default();
    settings.step(Field::AntiLag, true);
    assert!(settings.anti_lag);
    assert_eq!(layout::value_text(&settings, Field::AntiLag), "On");
    let text = file::render(&settings);
    assert!(text.contains("anti_lag = on"));
    assert!(file::parse(&text).expect("round trip").anti_lag);
    assert!(!file::parse("anti_lag = off").unwrap().anti_lag);
    assert!(matches!(
        file::parse("anti_lag = maybe"),
        Err(FileError::BadValue { line: 1, ref key, .. }) if key == "anti_lag"
    ));
    settings.reset(Field::AntiLag);
    assert!(!settings.anti_lag);
    assert_eq!(crate::model::no_anti_lag(), None, "no device yet: the row is open");
}

#[test]
fn the_two_thread_priorities_are_file_only_on_by_default_and_apart() {
    let of = |settings: &Settings| (settings.recorders_priority, settings.render_priority);
    assert_eq!(of(&Settings::default()), (true, true));
    assert!(!file::render(&Settings::default()).contains("_priority = on"), "an example while on");
    for (key, off) in [
        ("recorders_priority", Settings { recorders_priority: false, ..Settings::default() }),
        ("render_priority", Settings { render_priority: false, ..Settings::default() }),
    ] {
        let text = file::render(&off);
        assert!(text.contains(&format!("\n{key} = off")));
        assert_eq!(of(&file::parse(&text).expect("round trip")), of(&off), "one leaves the other on");
        assert_eq!(of(&file::parse(&format!("{key} = on")).unwrap()), (true, true));
        assert!(matches!(
            file::parse(&format!("{key} = maybe")),
            Err(FileError::BadValue { line: 1, key: ref bad, .. }) if bad == key
        ));
    }
}

#[test]
fn our_ray_tracing_walk_is_file_only_and_on_by_default() {
    assert!(Settings::default().rt_gather && !file::render(&Settings::default()).contains("\nrt_gather"), "an example while on");
    let text = file::render(&Settings { rt_gather: false, ..Settings::default() });
    assert!(text.contains("\nrt_gather = off") && !file::parse(&text).expect("round trip").rt_gather);
    assert!(matches!(file::parse("rt_gather = maybe"), Err(FileError::BadValue { line: 1, ref key, .. }) if key == "rt_gather"));
}

#[test]
fn the_early_submit_is_a_file_only_trial_off_by_default() {
    assert!(!Settings::default().early_submit);
    assert!(!file::render(&Settings::default()).contains("\nearly_submit"), "an example while off");
    let on = Settings { early_submit: true, ..Settings::default() };
    let text = file::render(&on);
    assert!(text.contains("\nearly_submit = on"));
    assert!(file::parse(&text).expect("round trip").early_submit);
    assert!(!file::parse("early_submit = off").unwrap().early_submit);
    assert!(matches!(
        file::parse("early_submit = maybe"),
        Err(FileError::BadValue { line: 1, ref key, .. }) if key == "early_submit"
    ));
}

#[test]
fn an_older_files_written_out_defaults_are_no_choice() {
    use crate::{effects::Effect, fixes::Fix};
    let old = "effect_vignette = on\neffect_dark_edges = on\neffect_heat_haze = off\n";
    let read = file::parse(old).expect("an older file").effects;
    assert!(!read.on(Effect::Vignette) && !read.on(Effect::DarkEdges) && !read.on(Effect::HeatHaze));
    let read = file::parse("fix_dry_rain = off\nfix_weather = off\nfix_full_pool = off\n").expect("an older file").fixes;
    assert!(read.on(Fix::DryRain) && read.on(Fix::Weather) && !read.on(Fix::FullPool));
    let mut chosen = Settings::default();
    chosen.effects.set(Effect::Vignette, true);
    chosen.fixes.set(Fix::Weather, false);
    chosen.fixes.set(Fix::DryRain, false);
    assert_eq!(file::parse(&file::render(&chosen)).expect("round trip"), chosen);
}

#[test]
fn the_first_person_view_is_off_by_default_and_changes_at_once() {
    assert!(!Settings::default().first_person);
    assert_eq!(Field::FirstPerson.applies(), Applies::Now);
    let mut settings = Settings::default();
    settings.step(Field::FirstPerson, true);
    assert_eq!(layout::value_text(&settings, Field::FirstPerson), "On");
    assert_eq!(file::parse(&file::render(&settings)).expect("round trip"), settings);
    assert!(matches!(file::parse("first_person = 1"), Err(FileError::BadValue { line: 1, .. })));
    settings.reset(Field::FirstPerson);
    for fov in FirstPersonFov::ALL {
        settings.first_person_fov = fov;
        settings.third_person_fov = fov;
        assert_eq!(file::parse(&file::render(&settings)).expect("round trip"), settings);
        assert_eq!(fov.degrees(), fov.key().parse().unwrap_or(0));
    }
    assert!(file::parse("first_person_fov = 97").is_err());
    settings.reset(Field::FirstPersonFov);
    settings.reset(Field::ThirdPersonFov);
    assert_eq!(settings, Settings::default());
}

#[test]
fn screen_effects_are_rows_and_file_keys_with_only_the_dark_border_left_out() {
    use crate::effects::{Effect, Effects};
    assert_eq!(Settings::default().effects, Effects::default());
    for effect in Effect::ALL {
        let default = Settings::default().effects.on(effect);
        assert_eq!(default, !matches!(effect, Effect::Vignette | Effect::DarkEdges));
        assert_eq!(Field::Effect(effect).applies(), Applies::NextLaunch);
        assert!(!Field::Effect(effect).of_the_title());
        assert!(!layout::label_text(Field::Effect(effect)).is_empty());
        assert!(!layout::about_text(&Settings::default(), Field::Effect(effect)).is_empty());
        assert_eq!(Tab::of(Field::Effect(effect)), Tab::Advanced);
        assert!(Tab::Advanced.rows(false).contains(&Row::Set(Field::Effect(effect))));
        let mut settings = Settings::default();
        settings.step(Field::Effect(effect), true);
        assert_eq!(settings.effects.on(effect), !default);
        assert_eq!(layout::value_text(&settings, Field::Effect(effect)), if default { "Off" } else { "On" });
        let text = file::render(&settings);
        assert!(text.contains(&format!("{} = {}", effect.key(), if default { "off" } else { "on" })), "{}", effect.key());
        assert_eq!(file::parse(&text).expect("round trip").effects, settings.effects);
        assert!(matches!(
            file::parse(&format!("{} = maybe", effect.key())),
            Err(FileError::BadValue { line: 1, ref key, .. }) if key == effect.key()
        ));
        settings.reset(Field::Effect(effect));
        assert_eq!(settings.effects.on(effect), default);
        for other in Effect::ALL.into_iter().filter(|other| *other != effect) {
            assert_eq!(settings.effects.on(other), other.default_on(), "{} leaves {} alone", effect.key(), other.key());
        }
    }
    let mut all_off = Settings::default();
    for effect in Effect::ALL {
        all_off.effects.set(effect, false);
    }
    let read = file::parse(&file::render(&all_off)).expect("round trip");
    assert_eq!(read.effects, Effects::NONE);
    all_off.give_back();
    assert_eq!(all_off.effects, Effects::NONE, "a console's settings leave the effects alone");
    all_off.reset_graphics();
    assert_eq!(all_off, Settings::default());
}

#[test]
fn the_removed_pipelines_key_of_an_older_file_changes_nothing() {
    for old in ["pipelines = all", "pipelines = on-demand"] {
        assert_eq!(file::parse(old).expect("ignored"), Settings::default());
    }
    assert!(!file::render(&Settings::default()).contains("pipelines"));
}

#[test]
fn the_conversion_threads_are_automatic_or_a_number_and_refuse_other_values() {
    let threads = |line: &str| file::parse(line).map(|s| s.conversion_threads);
    assert_eq!(Settings::default().conversion_threads, None);
    assert_eq!(threads("conversion_threads = auto"), Ok(None));
    assert_eq!(threads("conversion_threads = 1"), Ok(Some(1)));
    assert_eq!(threads("conversion_threads = 256"), Ok(Some(256)));
    for bad in ["0", "-1", "257", "99999", "4.5", "all", "AUTO", ""] {
        assert!(
            matches!(threads(&format!("conversion_threads = {bad}")), Err(FileError::BadValue { line: 1, ref key, .. }) if key == "conversion_threads"),
            "{bad:?} is refused by name"
        );
    }
    let six = Settings { conversion_threads: Some(6), ..Settings::default() };
    assert_eq!(file::parse(&file::render(&six)), Ok(six));
    assert!(file::render(&Settings::default()).contains("\nconversion_threads = auto\n"));
}

/// Whether the open menu shows a line starting with `words`.
fn menu_says(words: &str) -> bool {
    use crate::menu_view::{Scene, Shape};
    let mut scene = Scene::default();
    assert!(hub::scene((1920, 1080), 1.0, &mut scene).is_some(), "the menu is open");
    scene.shapes.iter().any(|s| matches!(s, Shape::Text { text, .. } if text.starts_with(words)))
}

#[test]
fn the_hub_gives_a_member_back_at_the_titles_own_value() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    hub::reset_for_test(Settings { perf_overlay: PerfOverlay::Off, ..Settings::default() });
    assert!(hub::key(vk::F10, false, false));
    hub::show_for_test(Field::Preset);
    assert!(hub::key(vk::RIGHT, false, false), "preset Low");
    assert!(hub::wants_title_own());
    hub::note_title_own([2; KNOB_COUNT]);
    hub::note_title_own([1; KNOB_COUNT]);
    assert!(!hub::wants_title_own(), "read once");
    while hub::take_title_request().is_some() {}
    hub::title_request_held("Waiting for the game's frame reset");
    assert!(menu_says("Waiting for the game's frame reset"));
    assert!(hub::key(vk::LEFT, false, false), "back to the title's own");
    assert!(hub::title_request_waiting(), "the own values are asked back now");
    let live = hub::take_title_request().expect("live part");
    let deferred = hub::take_title_request().expect("deferred part");
    let preset: Vec<u32> = knobs::preset_members().map(|i| KNOBS[i].offset).collect();
    // What the title ships, else what was read from it first.
    let own = |offset| {
        let index = KNOBS.iter().position(|k| k.offset == offset).expect("a row");
        crate::profiles::shipped(index).unwrap_or(2)
    };
    for store in live.stores.iter().chain(&deferred.stores) {
        assert!(preset.contains(&store.offset) && store.value == own(store.offset), "{store:?}");
    }
    let at_start = knobs::preset_members().filter(|i| KNOBS[*i].applies == Applies::NextLaunch).count();
    assert_eq!(live.stores.len() + deferred.stores.len() + at_start, preset.len());
    assert!(!menu_says("Waiting for the game's frame reset"), "a taken request clears the hold");
    assert!(hub::key(vk::ESCAPE, false, false));
}

#[test]
fn the_fix_keys_default_when_missing_and_refuse_other_values() {
    use crate::fixes::{Fix, Fixes};
    let old = file::parse("fps_cap = 60\n").expect("an older file");
    assert_eq!(old.fixes, Fixes::default());
    for fix in Fix::ALL {
        let key = fix.key();
        assert_eq!(old.fixes.on(fix), fix.default_on(), "{key}");
        let written = format!("\n{key} = {}\n", if fix.default_on() { "on" } else { "off" });
        assert!(file::render(&old).contains(&written), "{key} shows its default");
        let says_why = fix.about().iter().any(|line| line.starts_with("Off at first: "));
        assert_eq!(says_why, !fix.default_on(), "{key} says why it is off");
        for on in [true, false] {
            let text = format!("defaults = 2\n{key} = {}", if on { "on" } else { "off" });
            let read = file::parse(&text).expect("a choice");
            assert_eq!(read.fixes.on(fix), on, "{text}");
            for other in Fix::ALL.into_iter().filter(|other| *other != fix) {
                assert_eq!(read.fixes.on(other), other.default_on(), "{text} leaves {} alone", other.key());
            }
            assert_eq!(file::parse(&file::render(&read)).expect("round trip"), read);
        }
        for bad in ["", "1", "true", "ON"] {
            let text = format!("{key} = {bad}");
            assert!(
                matches!(file::parse(&text), Err(file::FileError::BadValue { line: 1, key: ref k, .. }) if k == key),
                "{text} is refused by name"
            );
        }
    }
    assert!(file::render(&Settings::default()).contains("# WARNING: saves made while this is on"));
}

/// Every row a window can show: the menu's tabs and their fields.
fn every_field() -> Vec<Field> {
    let rows = Tab::ALL.into_iter().flat_map(|tab| tab.rows(true));
    rows.filter_map(|row| if let Row::Set(field) = row { Some(field) } else { None }).collect()
}

#[test]
fn the_choices_of_a_field_are_the_ones_its_steps_reach() {
    let steps = |field: &Field| match field {
        // No console is the start: its own test (`menu_tests`).
        Field::Profile => false,
        Field::Title(index) => KNOBS[*index].state.adjustable(),
        _ => true,
    };
    for field in every_field().into_iter().filter(steps) {
        let start = Settings { undecided: crate::first_start::Undecided::NONE, ..Settings::default() };
        if matches!(field, Field::Title(index) if !KNOBS[index].state.adjustable()) {
            assert!(start.choices(field).is_empty(), "{field:?}: shown, not chosen");
            continue;
        }
        let mut choices = start.choices(field);
        if field == Field::Internal {
            // The menu steps through what this PC's main monitor shows.
            let offered = InternalResolution::offered(crate::monitor::pixels());
            choices.retain(|s| offered.contains(&s.internal) && s.drawable());
        }
        assert!(choices.contains(&start), "{field:?}");
        let mut now = start.clone();
        let mut reached = Vec::new();
        loop {
            reached.push(now.clone());
            now.step(field, true);
            if now == start {
                break;
            }
        }
        assert_eq!(reached.len(), choices.len(), "{field:?}");
        assert!(reached.iter().all(|s| choices.contains(s)), "{field:?}");
    }
}

#[test]
fn the_texts_for_the_users_own_upscaler_fit_the_menu() {
    for text in [layout::OWN_LABEL, layout::OWN_ABOUT, layout::OWN_MODEL] {
        assert!(text.len() <= knobs::ABOUT_MAX && text.is_ascii(), "{text}");
    }
}

#[test]
fn every_field_has_a_line_of_help_the_menu_can_draw() {
    for field in every_field() {
        let about = layout::about_text(&Settings::default(), field);
        assert!(!about.is_empty() && about.len() <= knobs::ABOUT_MAX && about.is_ascii(), "{field:?}: {about}");
    }
}

#[test]
fn hdr_is_a_file_key_off_by_default() {
    assert!(!Settings::default().hdr);
    assert!(file::render(&Settings::default()).contains("\nhdr = off\n"));
    let settings = Settings { hdr: true, ..Settings::default() };
    let text = file::render(&settings);
    assert!(text.contains("\nhdr = on\n"));
    assert!(file::parse(&text).expect("round trip").hdr);
    assert!(!file::parse("hdr = off").unwrap().hdr);
    assert!(!file::parse("fps_cap = 60").unwrap().hdr, "a file without the key is off");
    for word in ["1", "true", "On", "hdr10", ""] {
        assert!(
            matches!(file::parse(&format!("hdr = {word}")), Err(FileError::BadValue { line: 1, ref key, .. }) if key == "hdr"),
            "{word:?}"
        );
    }
}

#[test]
fn the_hidden_achievements_are_covered_unless_the_file_says_so() {
    let read = |line: &str| file::parse(line).map(|s| s.show_hidden_achievements);
    assert_eq!((read(""), read("show_hidden_achievements = on"), read("show_hidden_achievements = off")), (Ok(false), Ok(true), Ok(false)));
    assert!(matches!(read("show_hidden_achievements = yes"), Err(FileError::BadValue { line: 1, ref key, .. }) if key == "show_hidden_achievements"));
    let shown = Settings { show_hidden_achievements: true, ..Settings::default() };
    assert_eq!(file::parse(&file::render(&shown)), Ok(shown));
}

#[test]
fn the_texture_detail_is_the_titles_own_by_default_and_changes_at_once() {
    use crate::model::Share;
    assert_eq!(Settings::default().texture_detail.percent(), 100);
    assert_eq!(Field::TextureDetail.applies(), Applies::Now);
    assert_eq!(Tab::of(Field::TextureDetail), Tab::Graphics);
    let mut settings = Settings::default();
    for detail in Share::ALL {
        settings.texture_detail = detail;
        assert_eq!(file::parse(&file::render(&settings)).expect("round trip"), settings);
        assert_eq!(detail.percent(), detail.key().parse::<u8>().expect("a percentage"));
        assert!((50..=100).contains(&detail.percent()), "the title's own range");
    }
    assert!(file::parse("texture_detail = 40").is_err());
    settings.texture_detail = Share::P50;
    settings.set_preset(Some(0));
    assert_eq!(settings.texture_detail, Share::P50, "no preset touches it");
    settings.reset_graphics();
    assert_eq!(settings, Settings::default());
}

#[test]
fn beer_rr_uses_real_settings_roundtrip() {
    let settings = Settings::default();
    assert!(settings.ray_reconstruction == crate::nvidia::RayReconstruction::Off && !settings.max_ray_tracing && !settings.neural_rendering);
    let enabled = Settings { ray_reconstruction: crate::nvidia::RayReconstruction::F, max_ray_tracing: true, neural_rendering: true, ..settings };
    assert_eq!(file::parse(&file::render(&enabled)), Ok(enabled));
    assert!(file::parse("beer_raw_reflections = invalid").is_err());
}

/// Off without a key; on only where DLSS makes the picture.
#[test]
fn hair_is_drawn_finer_only_with_dlss() {
    let settings = Settings::default();
    assert!(!settings.fine_hair && !file::parse("").unwrap().fine_hair, "off unless the player wants it");
    let dlss = Settings { upscaler: Upscaler::Dlss, fine_hair: true, ..settings.clone() };
    assert!(dlss.draws_fine_hair());
    for other in Upscaler::ALL.into_iter().filter(|u| *u != Upscaler::Dlss) {
        assert!(!Settings { upscaler: other, ..dlss.clone() }.draws_fine_hair(), "{}", other.key());
    }
    assert!(!Settings { streamline: false, ..dlss.clone() }.draws_fine_hair());
    let off = file::parse(&file::render(&Settings { fine_hair: false, ..dlss })).unwrap();
    assert!(!off.fine_hair && !off.draws_fine_hair());
    assert!(file::parse("fine_hair = maybe").is_err());
}

/// On without a key, for players who had a file before it too; only where DLSS makes the picture.
#[test]
fn the_suns_shadows_are_steady_with_dlss_unless_not_wanted() {
    let dlss = Settings { upscaler: Upscaler::Dlss, ..file::parse("").unwrap() };
    assert!(dlss.has_steady_sun() && file::parse(&file::render(&dlss)).unwrap().has_steady_sun());
    for other in Upscaler::ALL.into_iter().filter(|u| *u != Upscaler::Dlss) {
        assert!(!Settings { upscaler: other, ..dlss.clone() }.has_steady_sun(), "{}", other.key());
    }
    assert!(!Settings { streamline: false, ..dlss.clone() }.has_steady_sun());
    let mut off = dlss;
    off.speed.set(crate::speed::SpeedKnob::SteadySun, 1);
    assert!(!file::parse(&file::render(&off)).unwrap().has_steady_sun());
}

/// Without a choice soft shadows are low with DLSS, for a player who took a console's
/// profile too; what somebody chose stays, and without DLSS the title's own does.
#[test]
fn soft_shadows_start_at_low_with_dlss_and_a_choice_stays() {
    use crate::profiles::Profile;
    let soft = crate::knobs::by_key(crate::knobs::SOFT_SHADOWS).unwrap();
    let dlss = Settings { upscaler: Upscaler::Dlss, ..Settings::default() };
    assert_eq!((dlss.title[soft], dlss.asked(soft)), (None, Some(0)));
    assert!((0..crate::knobs::KNOB_COUNT).all(|i| i == soft || dlss.asked(i) == dlss.title[i]));
    assert!(file::summary(&dlss).contains("title.soft_shadows=title(low)"));
    assert_eq!(Settings { upscaler: Upscaler::Native, ..dlss.clone() }.asked(soft), None);
    let mut off = dlss.clone();
    off.speed.set(crate::speed::SpeedKnob::SteadySun, 1);
    assert_eq!(off.asked(soft), None);
    for profile in Profile::OFFERED {
        let mut with = dlss.clone();
        with.set_profile(profile);
        assert_eq!((with.asked(soft), with.profile()), (Some(0), Some(profile)));
        // The player takes it higher by hand: that holds, also over the file.
        with.title[soft] = Some(2);
        assert_eq!(file::parse(&file::render(&with)).unwrap().asked(soft), Some(2), "{}", profile.key());
    }
    // A file of the last build: a profile had written high, or a player chose it: not to be told apart.
    let older = |profile: &str| format!("defaults = 2\nupscaler = dlss\nconsole_profile = {profile}\ntitle.soft_shadows = high\n");
    assert_eq!(file::parse(&older("series-x")).unwrap().asked(soft), Some(0));
    assert_eq!(file::parse(&older("ps5-pro")).unwrap().asked(soft), Some(0));
}

/// The title is asked for low at the start, for its own again once DLSS goes, and the
/// other way round.
#[test]
fn the_title_hears_of_soft_shadows_as_dlss_comes_and_goes() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let knob = &crate::knobs::KNOBS[crate::knobs::by_key(crate::knobs::SOFT_SHADOWS).unwrap()];
    crate::hub::reset_for_test(Settings { upscaler: Upscaler::Dlss, ..Settings::default() });
    crate::hub::note_title_own([2; crate::knobs::KNOB_COUNT]);
    let soft = crate::knobs::by_key(crate::knobs::SOFT_SHADOWS).unwrap();
    assert_eq!(crate::hub::title_menu::value(soft), knob.kind.bits(0));
    crate::hub::without_dlss("not here");
    assert_eq!(crate::hub::title_menu::value(soft), None, "never asked: the title's own");
}

/// Every level the player chose is in the title's first apply; what the title
/// reads once at its init has its own stores, and what the port does itself is not asked.
#[test]
fn the_titles_first_apply_gets_every_level_the_player_chose() {
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    hub::reset_for_test(Settings::default());
    assert_eq!(hub::asked_stores(), []);
    let mut wanted = 0;
    let mut settings = Settings::default();
    for (choice, knob) in settings.title.iter_mut().zip(KNOBS) {
        if knob.state.adjustable() && !knob.ours {
            *choice = Some(0);
            wanted += usize::from(knob.applies != Applies::NextLaunch);
        }
    }
    assert!(wanted > 0);
    hub::reset_for_test(settings);
    let stores = hub::asked_stores();
    assert_eq!(stores.len(), wanted);
    let lamps = &KNOBS[knobs::by_key("local_light_maps").expect("the row")];
    assert!(stores.iter().any(|store| (store.offset, store.value) == (lamps.offset, 0)));
    hub::reset_for_test(Settings::default());
}
