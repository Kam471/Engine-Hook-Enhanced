//! The words of the settings (names, values, help), shared by the F10 menu
//! ([`crate::menu_view`]) and the launcher.

use std::borrow::Cow;

use enginehook_keys::bindings::Action;
use enginehook_text::{Text, m, t};

use crate::hub::shortcuts;
use crate::knobs::{KNOBS, LEVELS};
use crate::model::{Applies, Field, Fsr4Model, Settings, Upscaler, own_upscaler};
use crate::words::{shown, switch};

/// The FSR 4 choice in the menu while the user's own upscaler answers its calls.
pub(crate) const OWN_LABEL: Text = t::F10_UPSCALER_OWN;
pub(crate) const OWN_ABOUT: Text = t::F10_UPSCALER_OWN_ABOUT;
pub(crate) const OWN_MODEL: Text = t::F10_UPSCALER_OWN_MODEL;

/// The value text of `field`.
pub fn value_text(settings: &Settings, field: Field) -> &'static str {
    match field {
        Field::FpsCap => settings.fps_cap.label(settings.present),
        Field::Present => settings.present.label(),
        Field::Internal => match settings.wide.size() {
            Some(_) => settings.wide.label(),
            None => settings.internal.label(),
        },
        Field::Upscaler if settings.upscaler == Upscaler::Temporal && own_upscaler() => OWN_LABEL.get(),
        Field::Upscaler => settings.upscaler.label(),
        Field::RenderScale => match settings.render_percent() {
            100 if !settings.upscaler.scales() => t::F10_SCALE_NATIVE.get(),
            _ if settings.upscaler == Upscaler::Rockstar => t::F10_SCALE_GAME.get(),
            100 => t::F10_SCALE_100.get(),
            77 => t::F10_SCALE_77.get(),
            67 => t::F10_SCALE_67.get(),
            59 => t::F10_SCALE_59.get(),
            50 => t::F10_SCALE_50.get(),
            _ => "?",
        },
        Field::Fsr4Model if settings.fsr4_model == Fsr4Model::Auto && own_upscaler() => t::F10_AUTO.get(),
        Field::Fsr4Model => settings.fsr4_model.label(),
        Field::DlssModel => settings.dlss_model.label(),
        Field::RayReconstruction => settings.ray_reconstruction.label(),
        Field::FrameGeneration => settings.frame_generation.label(),
        Field::SharpHud => switch(settings.sharp_hud),
        Field::FrameMaker => settings.frame_maker.label(),
        Field::NeuralRendering => switch(settings.neural_rendering),
        Field::FineHair => switch(settings.fine_hair),
        Field::Reflex => settings.reflex.label(),
        Field::Language => settings.language.label(),
        Field::InterfaceLanguage => crate::model::interface_language_label(settings.interface_language),
        Field::Subtitles => switch(settings.subtitles),
        Field::AntiLag => switch(settings.anti_lag),
        Field::MaxRayTracing => switch(settings.max_ray_tracing),
        Field::SpeedLimiter => switch(settings.speed_limiter),
        Field::Rumble => crate::trigger_rumble::rumble_label(settings.rumble),
        Field::TriggerRumble => settings.trigger_rumble.label(),
        Field::FirstPerson => switch(settings.first_person),
        Field::FirstPersonFov => settings.first_person_fov.label(),
        Field::ThirdPersonFov => settings.third_person_fov.label(),
        Field::TextureDetail => settings.texture_detail.label(),
        Field::LowVideoMemory => switch(settings.low_video_memory),
        Field::GrassDistance => settings.distances.grass.label(),
        Field::WorldDistances => settings.distances.world.label(),
        Field::Effect(effect) => switch(settings.effects.on(effect)),
        Field::HdrOutput => switch(settings.hdr),
        Field::Hdr(knob) => knob.shown(settings.hdr_look.get(knob)),
        Field::Neural(knob) => knob.shown(settings.neural_look.get(knob)),
        Field::Speed(knob) => settings.speed.choice(knob).1,
        Field::PerfOverlay => settings.perf_overlay.label(),
        Field::OverlayCorner => settings.overlay_corner.label(),
        Field::CounterSize => settings.counter_size.label(),
        Field::OverlayScale => match settings.overlay_scale {
            1 => t::F10_SIZE_SMALL.get(),
            2 => t::F10_SIZE_MEDIUM.get(),
            _ => t::F10_SIZE_LARGE.get(),
        },
        Field::Title(index) => match (KNOBS.get(index), settings.title.get(index).copied().flatten()) {
            (Some(_), None) => t::COMMON_DEFAULT.get(),
            (Some(knob), Some(choice)) => knob.kind.label(choice).map_or("?", shown),
            (None, _) => "?",
        },
        Field::Profile => match settings.profile() {
            Some(profile) => profile.label(),
            None if settings.title.iter().all(Option::is_none) => t::COMMON_DEFAULT.get(),
            None => t::COMMON_CUSTOM.get(),
        },
        Field::Preset => match settings.preset() {
            None => t::COMMON_CUSTOM.get(),
            Some(None) => t::COMMON_DEFAULT.get(),
            Some(Some(level)) => LEVELS.get(usize::from(level)).copied().map_or("?", shown),
        },
    }
}

/// The label of `field`.
pub fn label_text(field: Field) -> &'static str {
    label_in(field, Text::get)
}

/// The label of `field` in the language `read` takes.
pub(crate) fn label_in(field: Field, read: fn(Text) -> &'static str) -> &'static str {
    match field {
        Field::FpsCap => read(t::F10_FPS_CAP),
        Field::Present => read(t::F10_PRESENT),
        Field::Internal => read(t::F10_OUTPUT),
        Field::Upscaler => read(t::F10_UPSCALER),
        Field::RenderScale => read(t::F10_RENDER_SCALE),
        Field::Fsr4Model => read(t::F10_FSR4_MODEL),
        Field::Language => read(t::F10_LANGUAGE),
        Field::InterfaceLanguage => read(t::F10_INTERFACE_LANGUAGE),
        Field::Subtitles => read(t::F10_SUBTITLES),
        Field::DlssModel => read(t::F10_DLSS_MODEL),
        Field::RayReconstruction => "Ray Reconstruction",
        Field::FrameGeneration => read(t::F10_FRAME_GENERATION),
        // A product's name.
        Field::SharpHud => "Sharper HUD",
        Field::FrameMaker => read(t::F10_FRAME_MAKER),
        Field::NeuralRendering => "Neural Rendering",
        Field::FineHair => "Finer hair",
        Field::Reflex => "NVIDIA Reflex",
        // A product's name.
        Field::AntiLag => "AMD Anti-Lag 2",
        Field::FirstPerson => read(t::F10_FIRST_PERSON),
        Field::FirstPersonFov => read(t::F10_FIRST_PERSON_FOV),
        Field::ThirdPersonFov => read(t::F10_THIRD_PERSON_FOV),
        Field::TextureDetail => read(t::F10_TEXTURE_DETAIL),
        Field::LowVideoMemory => read(t::F10_LOW_MEMORY),
        Field::GrassDistance => read(t::F10_GRASS_DISTANCE),
        Field::WorldDistances => read(t::F10_WORLD_DISTANCES),
        Field::PerfOverlay => read(t::F10_PERF_OVERLAY),
        Field::OverlayCorner => read(t::F10_COUNTER_CORNER),
        Field::CounterSize => read(t::F10_COUNTER_SIZE),
        Field::OverlayScale => read(t::F10_TEXT_SIZE),
        Field::Title(index) => KNOBS.get(index).map_or("?", |k| read(k.label)),
        Field::Preset => read(t::F10_PRESET),
        Field::Profile => read(t::F10_PROFILE),
        Field::Effect(effect) => read(effect.name()),
        Field::MaxRayTracing => "Max Ray Tracing (Beer RR)",
        Field::SpeedLimiter => read(t::F10_SPEED_LIMITER),
        Field::Rumble => "Controller rumble",
        Field::TriggerRumble => "Xbox trigger rumble",
        Field::HdrOutput => "HDR output",
        Field::Hdr(knob) => knob.label(),
        Field::Neural(knob) => knob.label(),
        Field::Speed(knob) => knob.label(),
    }
}

/// [`label_text`] in the menu: with the key in force that does the same, when
/// there is one.
pub(crate) fn label_with_key(field: Field) -> Cow<'static, str> {
    let label = label_text(field);
    let key = if field == Field::PerfOverlay { shortcuts::name(Action::PerformanceDisplay) } else { None };
    key.map_or(Cow::Borrowed(label), |key| m::f10_value_with_note(label, &key).into())
}

/// The one-line description of `field` shown under the focused row.
pub fn about_text(settings: &Settings, field: Field) -> &'static str {
    match field {
        Field::Upscaler if settings.upscaler == Upscaler::Temporal && own_upscaler() => OWN_ABOUT.get(),
        Field::Fsr4Model if own_upscaler() => OWN_MODEL.get(),
        Field::Upscaler => settings.upscaler.about().get(),
        Field::FrameGeneration if crate::nvidia::missing().generation_later => "The game was started with it off: begins at the next start.",
        _ => help_in(field, Text::get),
    }
}

/// That description, whatever is chosen, in the language `read` takes.
pub(crate) fn help_in(field: Field, read: fn(Text) -> &'static str) -> &'static str {
    match field {
        Field::Title(index) => KNOBS.get(index).map_or("", |k| read(k.about)),
        Field::Upscaler => read(t::F10_UPSCALER),
        Field::Preset => read(t::F10_PRESET_ABOUT),
        Field::Profile => read(t::F10_PROFILE_ABOUT),
        Field::FpsCap => read(t::F10_FPS_CAP_ABOUT),
        Field::Present => read(t::F10_PRESENT_ABOUT),
        Field::Internal => read(t::F10_OUTPUT_ABOUT),
        Field::RenderScale => read(t::F10_RENDER_SCALE_ABOUT),
        Field::Fsr4Model => read(t::F10_FSR4_MODEL_ABOUT),
        Field::PerfOverlay => read(t::F10_PERF_OVERLAY_ABOUT),
        Field::OverlayCorner => read(t::F10_COUNTER_CORNER_ABOUT),
        Field::CounterSize => read(t::F10_COUNTER_SIZE_ABOUT),
        Field::OverlayScale => read(t::F10_TEXT_SIZE_ABOUT),
        Field::Language => read(t::F10_LANGUAGE_ABOUT),
        Field::InterfaceLanguage => read(t::F10_INTERFACE_LANGUAGE_ABOUT),
        Field::Subtitles => read(t::F10_SUBTITLES_ABOUT),
        Field::AntiLag => read(t::F10_ANTI_LAG_ABOUT),
        Field::FirstPerson => read(t::F10_FIRST_PERSON_ABOUT),
        Field::FirstPersonFov => read(t::F10_FIRST_PERSON_FOV_ABOUT),
        Field::ThirdPersonFov => read(t::F10_THIRD_PERSON_FOV_ABOUT),
        Field::TextureDetail => read(t::F10_TEXTURE_DETAIL_ABOUT),
        Field::LowVideoMemory => read(t::F10_LOW_MEMORY_ABOUT),
        Field::GrassDistance => read(t::F10_GRASS_DISTANCE_ABOUT),
        Field::WorldDistances => read(t::F10_WORLD_DISTANCES_ABOUT),
        Field::DlssModel => read(t::F10_DLSS_MODEL_ABOUT),
        Field::RayReconstruction => read(t::F10_RAY_RECONSTRUCTION_ABOUT),
        Field::FrameGeneration => read(t::F10_FRAME_GENERATION_ABOUT),
        Field::SharpHud => "Keeps prompts and HUD sharp in the extra frames.",
        Field::FrameMaker => read(t::F10_FRAME_MAKER_ABOUT),
        Field::NeuralRendering => "DLSS 5. Needs nvngx_dlssnr.dll. Costs FPS. Ctrl+F3.",
        Field::FineHair => "Thinner, sharper strands. Needs DLSS. Restart to apply.",
        Field::Reflex => read(t::F10_REFLEX_ABOUT),
        Field::MaxRayTracing => read(t::F10_MAX_RAY_TRACING_ABOUT),
        Field::SpeedLimiter => read(t::F10_SPEED_LIMITER_ABOUT),
        Field::Rumble => "How hard the grips shake. 100 % is the game's own.",
        Field::TriggerRumble => "Extra: the car in an Xbox pad's triggers. Off: as the game.",
        Field::HdrOutput => "HDR10 picture. Turn on HDR in Windows first, then restart.",
        Field::Hdr(knob) => knob.about(),
        Field::Neural(knob) => knob.about(),
        Field::Speed(knob) => knob.about(),
        Field::Effect(effect) => read(effect.about()),
    }
}

/// Which way `field` costs speed or memory, one menu line, in the language
/// `read` takes; `None`: its line of help says it, or there is nothing to say.
pub(crate) fn cost_in(field: Field, read: fn(Text) -> &'static str) -> Option<&'static str> {
    let text = match field {
        Field::Title(index) => KNOBS.get(index)?.cost?,
        Field::TextureDetail => t::F10_COST_TEXTURE_DETAIL,
        Field::GrassDistance => t::F10_COST_GRASS,
        Field::WorldDistances => t::F10_COST_NEARER,
        Field::Effect(_) => t::F10_COST_ON_GPU,
        _ => return None,
    };
    Some(read(text))
}

/// The help of `field` as the launcher shows it: what it changes and what it
/// costs. When it counts is one line for the whole page there; F10 shows the
/// same two under its list, and [`applies_text`] with them.
pub fn help_text(settings: &Settings, field: Field) -> String {
    let about = about_text(settings, field);
    if matches!(field, Field::Title(index) if KNOBS.get(index).is_none_or(|knob| !knob.state.adjustable())) {
        return about.to_owned();
    }
    let parts: Vec<&str> = std::iter::once(about).chain(cost_in(field, Text::get)).collect();
    parts.join(". ")
}

/// When a change shows, in a word or two for a row.
pub fn applies_mark(applies: Applies) -> &'static str {
    let text = match applies {
        Applies::Now => t::F10_MARK_NOW,
        Applies::TitleReset => t::F10_MARK_PAUSE,
        Applies::NextLaunch => t::F10_MARK_NEXT_START,
        Applies::NotWired => t::F10_MARK_NOT_USED,
    };
    text.get()
}

/// When a change of `field` shows, as a sentence.
pub fn applies_text(field: Field) -> &'static str {
    let text = match (field, field.applies()) {
        (_, Applies::Now) => t::F10_APPLIES_NOW,
        (Field::Preset | Field::Profile, Applies::TitleReset) => t::F10_APPLIES_PART_PAUSE,
        (Field::Preset | Field::Profile, Applies::NextLaunch) => t::F10_APPLIES_PART_NEXT_START,
        (_, Applies::TitleReset) => t::F10_APPLIES_PAUSE,
        (_, Applies::NextLaunch) => t::F10_APPLIES_NEXT_START,
        (_, Applies::NotWired) => t::F10_APPLIES_NOT_USED,
    };
    text.get()
}
