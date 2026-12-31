//! The table of the title's settings: its members, its levels and what each row asks for.

use crate::file::{self, FileError};
use crate::knobs::{self, COLLECTION_LEN, GONE, KNOB_COUNT, KNOBS, Kind, NO_MEMBER, Store, TitleRequest};
use crate::model::{Applies, Field, FpsCap, Settings};

/// The title's member names, by table order (the names live only here: the
/// table keeps the hashes the title's parser records carry).
const TITLE_NAMES: [&str; KNOB_COUNT] = [
    "ambientLightingQuality",
    "directionalShadowQuality",
    "globalIlluminationQuality",
    "hairQuality",
    "lightingQuality",
    "localShadowQuality",
    "mirrorQuality",
    "particleQuality",
    "reflectionQuality",
    "taa",
    "tessellation",
    "decalQuality",
    "particleLightingQuality",
    "scatteringVolumeQuality",
    "terrainQuality",
    "terrainShadowQuality",
    "treeQuality",
    "imposterQuality",
    "volumetricsLightingQuality",
    "volumetricsRaymarchQuality",
    "waterLightingQuality",
    "waterReflectionQuality",
    "waterRefractionQuality",
    "waterSimulationQuality",
    "waterTessellationQuality",
    "bvhQuality",
    "rtDirectionalShadows",
    "alphaTransmission",
    "hairSimulationQuality",
    "textureStreamingQuality",
    "shadowGrassShadows",
    "lodScale",
    "texLodScale_Global",
    "smallCullThreshold",
    "maxTexUpgradesPerFrame",
    "vehicleLodBias",
    "directionalScreenSpaceShadowQuality",
    "worldHeightShadowQuality",
    "shadowAlphaTintedShadows",
    "shadowParticleShadows",
    "vrsEnabled",
    "subsurfaceScatterQuality",
    "damageModelsEnabled",
    "decorationResolutionShift",
    "deepsurfaceQuality",
    "hairGpuMemoryBudget",
    "motionBlur",
    "motionBlurLimit",
    "motionBlurScale",
    "POMQuality",
    "rtLocalShadows",
    "rtLODLightShadows",
    "shadowAlphaShadowQuality",
    "shadowSoftShadows",
    "sharpenEnabled",
    "ssroSampleCount",
    "vehicleMaxTextureQuality",
    "vehicleHDCount",
    "volumetricsRaymarchResolutionUnclamped",
    "waterReflectionResX",
    "waterReflectionResY",
    "waterReflectionSSR",
    "waterSurfaceWaveSimQuality",
    "weaponMaxTextureQuality",
    "timecycleQuality",
    "manualMipBias",
    "texLodScale_Mat_High",
    "texLodScale_Mat_Med",
    "texLodScale_Mat_Low",
    "texLodScale_Buildings",
    "texLodScale_Objects",
    "texLodScale_HD",
    "texLodScale_OrphanHD",
    "texLodScale_LOD",
    "texLodScale_SLOD1",
    "texLodScale_SLOD2",
    "texLodScale_SLOD3",
    "texLodScale_SLOD4",
    "lensFlaresScreenResDivExponent",
    "tripleBuffered",
    "resolutionFullscreen",
    "frameRateLimit",
    "vSync",
    "uiOverlay",
    "uiResolution",
    "windowed",
    "resolutionWindowed",
    "behavior",
    "components",
    "motion",
    "timeslicing",
    "voiceBudget",
    "ambisonicBudget",
    "environmentGroups",
    "environmentMetrics",
    "lowFrequencySoundUpdate",
    "quality",
    "anisotropicFiltering",
    "fsrSharpen",
    "furDisplayQuality",
    "pedMaxTextureQuality",
    "pedPropMaxTextureQuality",
    "rtDynamicShadows",
    "shadowLongShadows",
    "sharpenIntensity",
    "mapMSAA",
    "adapterIndex",
    "outputIndex",
];

/// The member names of the settings without a row, by the order of their list.
const GONE_NAMES: [&str; GONE.len()] = [
    "desiredFPS",
    "fsrQuality",
    "graphicsQualityPreset",
    "textureQuality",
    "volumetricsQuality",
    "waterQuality",
    "asyncComputeEnabled",
    "grassLod",
    "scalingMode",
    "transferQueuesEnabled",
    "treeTessellationEnabled",
    "pedDensity",
    "vehicleDensity",
    "pauseOnFocusLoss",
    "videoCardDescription",
];

/// The title's request diff: the collection offsets whose change needs the
/// frame reset, as its body compares them.
const RESET_DIFF: &[u32] = &[
    0x1f8, 0x204, 0x208, 0x200, 0x1fc, 0x214, 0x20c, 0x7c, 0x54, 0x44, 0x58, 0x48, 0x50, 0x68, 0x74, 0x6c, 0x78, 0x60,
    0x20, 0xb4, 0x144, 0x11c, 0x16c, 0xb8, 0x194, 0x198, 0x148, 0x190, 0x128, 0x15c, 0x170, 0x19c, 0x1ac, 0x1b0, 0x1b4,
];

#[test]
fn knob_hashes_are_the_titles_member_names() {
    assert_eq!(KNOBS.len(), KNOB_COUNT);
    for (knob, name) in KNOBS.iter().zip(TITLE_NAMES) {
        assert_eq!(knobs::joaat(name), knob.hash, "{name}");
    }
    for (gone, name) in GONE.iter().zip(GONE_NAMES) {
        assert_eq!(knobs::joaat(name), gone.hash, "{name}");
    }
    // The quality enum's value names.
    assert_eq!(knobs::joaat("Low"), 0x0ad8_68c9);
    assert_eq!(knobs::joaat("Ultra"), 0xc1a9_9b04);
}

#[test]
fn knobs_are_distinct_aligned_and_inside_the_collection() {
    for (i, a) in KNOBS.iter().enumerate() {
        let width = u32::from(a.kind.width());
        let there = a.offset != NO_MEMBER;
        assert!(!there || a.offset % width == 0 && a.offset + width <= COLLECTION_LEN, "{}", a.key);
        assert_eq!(a.span().is_some(), there, "{}", a.key);
        let distinct = |b: &knobs::Knob| (!there || b.offset != a.offset) && b.key != a.key && b.hash != a.hash && b.label != a.label;
        assert!(KNOBS[i + 1..].iter().all(distinct), "{}", a.key);
        assert!(!a.state.adjustable() || there && a.kind.count() >= 2, "{}", a.key);
    }
    for gone in GONE {
        assert!(KNOBS.iter().all(|k| k.key != gone.key && k.hash != gone.hash && (k.offset != gone.offset || k.offset == NO_MEMBER)), "{}", gone.key);
        assert!(gone.span().is_none_or(|span| span.end <= COLLECTION_LEN as usize), "{}", gone.key);
    }
    // The first 25 keep their order by offset (stable menu and file order).
    assert!(KNOBS[..25].windows(2).all(|w| w[0].offset < w[1].offset));
}

#[test]
fn deferred_marks_follow_the_titles_reset_diff() {
    for knob in KNOBS {
        if knob.state.adjustable() && knob.applies != Applies::NextLaunch {
            assert_eq!(knob.applies == Applies::TitleReset, RESET_DIFF.contains(&knob.offset), "{}", knob.key);
        }
        assert_eq!(Field::Title(knobs::by_key(knob.key).unwrap()).applies() == Applies::TitleReset, (knob.applies == Applies::TitleReset));
    }
}

#[test]
fn every_choice_round_trips_through_its_file_value() {
    for knob in KNOBS {
        for choice in 0..knob.kind.count() as u8 {
            let value = knob.kind.file_value(choice).unwrap();
            assert_eq!(knob.kind.parse(&value), Some(choice), "{} {value}", knob.key);
            let bits = knob.kind.bits(choice).unwrap();
            assert_eq!(knob.kind.label_of_bits(bits), knob.kind.label(choice), "{}", knob.key);
        }
    }
    let lod = &KNOBS[knobs::by_key("draw_distance").unwrap()];
    assert_eq!(lod.kind.bits(2), Some(1.0f32.to_bits()), "1 is the record default");
    assert_eq!(KNOBS[knobs::by_key("motion_blur").unwrap()].kind, Kind::Switch);
}

#[test]
fn title_requests_hold_only_the_set_levels() {
    let mut levels = [None; KNOB_COUNT];
    levels[knobs::by_key("taa").unwrap()] = Some(0);
    levels[knobs::by_key("lighting").unwrap()] = Some(1);
    levels[knobs::by_key("damage_models").unwrap()] = Some(1);
    // Read once at the start, and nothing in the title reads it: never asked.
    levels[knobs::by_key("particle_occlusion").unwrap()] = Some(1);
    levels[knobs::by_key("water_lighting").unwrap()] = Some(3);
    let mut request = TitleRequest::of(&levels);
    let s = |offset, value, width, deferred| Store { offset, value, width, deferred };
    assert_eq!(request.stores, vec![s(0x64, 2, 4, false), s(0x7c, 0, 4, true), s(0xac, 1, 1, false)]);
    let live = request.take_live();
    assert_eq!(live.stores, vec![s(0x64, 2, 4, false), s(0xac, 1, 1, false)]);
    assert_eq!(request.stores, vec![s(0x7c, 0, 4, true)], "the deferred one stays");
}

#[test]
fn every_member_says_what_it_changes_in_one_line() {
    for knob in KNOBS {
        assert!(!knob.about.is_empty() && knob.about.len() <= knobs::ABOUT_MAX, "{}: {}", knob.key, knob.about);
        assert!(knob.about.is_ascii(), "{}", knob.key);
        assert!(knob.label.len() <= 26 && knob.label.is_ascii(), "{}: {}", knob.key, knob.label);
        for why in knob.state.why().into_iter().chain(knob.risk.map(enginehook_text::Text::get)) {
            assert!(!why.is_empty() && why.len() <= knobs::ABOUT_MAX && why.is_ascii(), "{}: {why}", knob.key);
        }
        assert!(knob.risk.is_none() || knob.state == knobs::State::Works && knob.apart, "{}: a risk is of a row that works", knob.key);
        // What a row that works costs is part of its help.
        assert_eq!(knob.cost.is_some(), knob.state == knobs::State::Works, "{}", knob.key);
        assert!(knob.cost.is_none_or(|cost| cost.len() <= knobs::ABOUT_MAX && cost.is_ascii()), "{}", knob.key);
        for choice in 0..knob.kind.count() as u8 {
            assert!(knob.kind.label(choice).is_some_and(|l| l.len() <= 17), "{}", knob.key);
        }
    }
    // Labels follow the member names; the file keys stay.
    let label = |key| KNOBS[knobs::by_key(key).unwrap()].label;
    assert_eq!(label("sun_cascades"), "Sun shadows");
    assert_eq!(label("local_light_maps"), "Local light shadows");
    assert_eq!(label("planar_reflections"), "Mirrors");
    assert_eq!(label("terrain_sun_maps"), "Terrain shadows");
    assert_eq!(label("grass_sun_occlusion"), "Grass shadows");
}

#[test]
fn taa_is_off_reduced_or_on_and_no_preset_turns_it_off() {
    let taa = knobs::by_key("taa").unwrap();
    assert_eq!(KNOBS[taa].kind.count(), 3);
    assert_eq!(KNOBS[taa].kind.bits(0), Some(0), "off is the member's 0");
    assert_eq!((KNOBS[taa].kind.bits(1), KNOBS[taa].kind.bits(2)), (Some(1), Some(2)), "reduced, and the consoles' own");
    assert_eq!(file::parse("title.taa = on").map(|s| s.title[taa]), Ok(Some(2)), "an earlier build's on is the full one");
    assert!(KNOBS[taa].applies == Applies::TitleReset, "the reset diff lists +0x7C");
    assert_eq!(file::parse("title.taa = off").map(|s| s.title[taa]), Ok(Some(0)));
    assert!(matches!(file::parse("title.taa = low"), Err(FileError::BadValue { .. })));
    assert!(knobs::preset_members().all(|i| i != taa));
    let mut settings = Settings::default();
    settings.set_preset(Some(0));
    assert_eq!(settings.title[taa], None, "a Low preset leaves anti-aliasing to the title");
}

#[test]
fn a_row_that_does_nothing_shows_a_reason_and_takes_no_value() {
    let old = "title.surface_relief = high\ntitle.water_lighting = ultra\ntitle.long_shadows = whatever\ntitle.hair = low";
    let settings = file::parse(old).expect("an earlier build's file loads");
    assert_eq!(settings.title.iter().flatten().count(), 1, "only the hair");
    assert_eq!(settings.title[knobs::by_key("hair").unwrap()], Some(0));
    assert!(!file::render(&settings).contains("title.surface_relief"));
    for (index, knob) in KNOBS.iter().enumerate().filter(|(_, k)| !k.state.adjustable()) {
        assert!(knob.state.why().is_some(), "{}", knob.key);
        let mut settings = Settings::default();
        settings.step(Field::Title(index), true);
        settings.set_preset(Some(3));
        assert_eq!(settings.title[index], None, "{}", knob.key);
        // Even a value put there some other way never reaches the title.
        settings.title = [None; KNOB_COUNT];
        settings.title[index] = Some(1);
        assert!(TitleRequest::of(&settings.title).is_empty(), "{}", knob.key);
        assert!(knobs::start_stores(&settings.title, |_| Some(1)).iter().all(|s| s.offset != knob.offset), "{}", knob.key);
    }
}

/// An older file with a line of each setting taken out, with a value or not
/// set, opens with nothing to say and keeps the rest.
#[test]
fn a_line_of_a_row_taken_out_costs_nothing() {
    let mut old = String::from("fps_cap = 90\n");
    for (at, gone) in GONE.iter().enumerate() {
        old += &format!("title.{} = {}\n#title.{0} = low\n", gone.key, ["high", "off", "12"][at % 3]);
    }
    old += "# mine\ntitle.hair = low\n";
    let read = file::parse_all(&old);
    assert!(read.wrong.is_empty() && read.unknown.is_empty() && read.first_unused().is_none());
    let hair = knobs::by_key("hair").unwrap();
    assert_eq!((read.settings.fps_cap, read.settings.title[hair]), (FpsCap::whole(90), Some(0)));
    assert_eq!(read.settings.title.iter().flatten().count(), 1);
    let new = file::render(&read.settings);
    assert!(GONE.iter().all(|gone| !new.contains(&format!("title.{} ", gone.key))));
    assert_eq!(file::parse(&new), Ok(read.settings));
}

#[test]
fn ray_tracing_has_no_off() {
    for knob in KNOBS.iter().filter(|k| k.key.starts_with("rt_")) {
        assert!(knob.kind == Kind::Level || ["rt_far_lights", "rt_moving_things"].contains(&knob.key), "{}: only levels", knob.key);
    }
    // Off is what the title ships for these lamps; the lamps near stay.
    let far = &KNOBS[knobs::by_key("rt_far_lights").unwrap()];
    assert!(far.apart && far.applies == Applies::NextLaunch);
}

#[test]
fn values_the_titles_menu_has_not_are_marked_or_gone() {
    let row = |key| &KNOBS[knobs::by_key(key).unwrap()];
    for (key, inside) in [("draw_distance", [0.75, 1.0]), ("vehicle_detail_bias", [0.0, 1.0])] {
        let Kind::Choices(list) = row(key).kind else { panic!("{key}: a list") };
        for choice in list {
            let value = f32::from_bits(choice.bits);
            assert_eq!(choice.label.contains("beyond"), value < inside[0] || value > inside[1], "{key} {}", choice.label);
        }
        assert!(row(key).risk.is_some());
    }
    assert!(row("water_tessellation").risk.is_some(), "its Ultra is a level of its own");
    // Ultra is High in the title's code: gone, and an older file still loads.
    let grass = knobs::by_key("grass_sun_occlusion").unwrap();
    assert_eq!(KNOBS[grass].kind.count(), 2);
    assert_eq!(file::parse("title.grass_sun_occlusion = ultra").map(|s| s.title[grass]), Ok(Some(1)));
    let mut settings = Settings::default();
    settings.set_preset(Some(3));
    assert_eq!((settings.title[grass], settings.preset()), (Some(1), Some(Some(3))));
}

/// Levels that are the same: the menu names one of them,
/// and a file or a console's preset with another means that one.
#[test]
fn levels_that_do_the_same_are_one_choice() {
    // For Low, Medium, High and Ultra: the level the row takes.
    let rows = [
        ("reflections", [0, 2, 2, 2]),
        ("lighting", [0, 2, 2, 2]),
        ("alpha_transmission", [0, 2, 2, 2]),
        ("grass_sun_occlusion", [0, 2, 2, 2]),
        ("skin_scattering", [1, 1, 2, 2]),
        ("decals", [1, 1, 2, 2]),
        ("imposters", [1, 1, 2, 3]),
        ("terrain", [0, 1, 2, 2]),
        ("see_through_shadows", [0, 1, 2, 2]),
        ("ai_motion", [0, 1, 2, 2]),
        ("audio_voices", [0, 1, 2, 2]),
        ("audio_ambisonics", [0, 1, 2, 2]),
        ("audio_groups", [0, 1, 2, 2]),
        ("audio_metrics", [0, 1, 2, 2]),
        ("physics", [0, 1, 2, 2]),
    ];
    let all = KNOBS.iter().filter(|k| matches!(k.kind, Kind::Levels(_)));
    assert_eq!(all.count(), rows.len());
    for (key, stored) in rows {
        let index = knobs::by_key(key).unwrap();
        let kind = KNOBS[index].kind;
        for (level, bits) in stored.into_iter().enumerate() {
            let read = file::parse(&format!("title.{key} = {}", knobs::LEVELS[level])).unwrap();
            assert_eq!(kind.bits(read.title[index].unwrap()), Some(bits), "{key} {level}");
            assert_eq!(kind.choice_of_bits(level as u32), read.title[index], "{key} {level}");
        }
        assert_eq!(kind.label_of_bits(knobs::CUSTOM_LEVEL), Some("Custom"));
    }
    // The title tests this number against 0 only.
    let hd = knobs::by_key("hd_vehicles").unwrap();
    for (value, bits) in [("0", 0), ("1", 2), ("10", 2), ("off", 0), ("on", 2)] {
        let read = file::parse(&format!("title.hd_vehicles = {value}")).unwrap();
        assert_eq!(KNOBS[hd].kind.bits(read.title[hd].unwrap()), Some(bits), "{value}");
    }
}

/// The change listeners of the title read them; no preset of quality sets them.
#[test]
fn sound_motion_and_physics_can_be_set() {
    for (key, offset, width) in [
        ("audio_voices", 0x258, 4),
        ("audio_ambisonics", 0x25c, 4),
        ("audio_groups", 0x260, 4),
        ("audio_metrics", 0x264, 4),
        ("audio_slow_updates", 0x268, 1),
        ("ai_motion", 0x240, 4),
        ("physics", 0x298, 4),
    ] {
        let index = knobs::by_key(key).unwrap();
        assert!(KNOBS[index].state.adjustable() && knobs::preset_members().all(|i| i != index), "{key}");
        let mut choices = [None; KNOB_COUNT];
        assert!(TitleRequest::of(&choices).is_empty(), "left to the title, nothing is asked");
        choices[index] = Some(1);
        assert_eq!(TitleRequest::of(&choices).stores, [Store { offset, value: 1, width, deferred: false }], "{key}");
    }
    let mut settings = Settings::default();
    settings.set_profile(crate::profiles::Profile::SeriesS);
    let level = |key| settings.title[knobs::by_key(key).unwrap()];
    assert_eq!([level("physics"), level("ai_motion"), level("audio_voices")], [Some(1), Some(1), Some(2)], "as its own preset says");
}

/// The title never gets a value of ours it does not read.
#[test]
fn the_anisotropy_is_this_programs_work() {
    let index = knobs::by_key(knobs::ANISOTROPY).unwrap();
    assert_eq!(Settings::default().anisotropy(), None, "the title's own");
    for (value, taps) in [("1", 1), ("4", 4), ("16", 16)] {
        let settings = file::parse(&format!("title.anisotropic_filtering = {value}")).unwrap();
        assert_eq!(settings.anisotropy(), Some(taps));
        assert!(TitleRequest::of(&settings.title).is_empty());
        assert_eq!(knobs::start_stores(&settings.title, |_| Some(1)), knobs::start_stores(&[None; KNOB_COUNT], |_| Some(1)));
        assert_eq!(settings.untested().map(|untested| untested.rows), Some(vec![index]));
    }
    assert!(matches!(file::parse("title.anisotropic_filtering = 3"), Err(FileError::BadValue { .. })));
}

/// What nobody reads, or has no weight, is no choice.
#[test]
fn a_row_without_effect_is_no_choice() {
    let idle = ["water_lighting", "water_reflection_width", "water_reflection_height", "vehicle_textures", "weapon_textures"];
    for key in idle {
        let index = knobs::by_key(key).unwrap();
        assert!(matches!(KNOBS[index].state, knobs::State::NoEffect(_)), "{key}");
        assert!(Settings::default().choices(Field::Title(index)).is_empty(), "{key}");
    }
}

#[test]
fn every_row_of_the_titles_hidden_menu_is_here() {
    use knobs::Section;
    let sections = [Section::Video, Section::AdvancedGraphics, Section::Graphics];
    let rows = sections.map(|section| KNOBS.iter().filter(|k| k.section() == Some(section)).count());
    let gone = sections.map(|section| GONE.iter().filter(|k| k.section() == Some(section)).count());
    assert_eq!((rows, gone), ([4, 49, 13], [0, 4, 6]), "its 76 rows");
}

#[test]
fn triple_buffering_is_a_start_member_of_its_own() {
    let index = knobs::by_key(knobs::TRIPLE_BUFFERING).unwrap();
    assert_eq!((KNOBS[index].offset, KNOBS[index].kind.width()), (0x20c, 1));
    let mut choices = [None; KNOB_COUNT];
    let asked = |choices: &[Option<u8>; KNOB_COUNT]| knobs::start_stores(choices, |_| None).iter().find(|s| s.offset == 0x20c).map(|s| s.value);
    assert_eq!(asked(&choices), None, "the title's own");
    choices[index] = Some(1);
    assert_eq!(asked(&choices), Some(1));
    assert!(TitleRequest::of(&choices).is_empty(), "never while the title runs: its targets are made at the start");
    assert_eq!(Settings::default().title[index], None, "off unless chosen");
}

#[test]
fn advanced_rows_go_back_alone() {
    let mut settings = Settings::default();
    let (ordinary, advanced) = (knobs::by_key("hair").unwrap(), knobs::by_key("mip_bias").unwrap());
    settings.title[ordinary] = Some(0);
    settings.title[advanced] = Some(0);
    settings.fps_cap = FpsCap::whole(120);
    settings.reset_advanced();
    assert_eq!((settings.title[ordinary], settings.title[advanced], settings.fps_cap), (Some(0), None, FpsCap::whole(120)));
}

#[test]
fn a_member_given_back_is_asked_at_the_titles_own_value() {
    let mut choices = [None; KNOB_COUNT];
    let mut restore = [None; KNOB_COUNT];
    restore[0] = Some(2);
    choices[4] = Some(1);
    restore[4] = Some(1);
    let request = TitleRequest::with_restore(&choices, &restore);
    let s = |offset, value, deferred| Store { offset, value, width: 4, deferred };
    assert_eq!(request.stores, vec![s(0x44, 2, true), s(0x64, 2, false)], "a choice wins over the own value");
    assert!(TitleRequest::with_restore(&[None; KNOB_COUNT], &[None; KNOB_COUNT]).is_empty());
}
