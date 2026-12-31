//! The settings hub's overlay into the present: the source the backend's
//! overlay draws ([`enginehook_d3d12::overlay`]), and the settings file's
//! load at boot.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use enginehook_contract::refusal::Refusal;
use enginehook_d3d12::overlay::{self, Source, hud, menu, panel};
use enginehook_d3d12::pipeline::prepare::compile_progress;
use enginehook_d3d12::present::frame_log;
use enginehook_d3d12::upscale::model::Offer;
use enginehook_settings::first_start::Found;
use enginehook_settings::low_memory;
use enginehook_settings::model::Field;
use enginehook_settings::hud::Notice;
use enginehook_settings::{file, hub};

use super::unlocked;

/// A second registration of the overlay source.
pub const SOURCE_TWICE: Refusal = Refusal::new("title-settings-overlay-source-twice");

/// Loads the settings file from the host's data folder and registers the
/// overlay's source. Until this runs F9/F10 are the title's keys and the
/// overlay draws nothing. Returns the settings the boot's other seams read.
pub fn start(data_dir: &std::path::Path) -> Result<enginehook_settings::model::Settings, Refusal> {
    let settings = load(data_dir);
    if let Some(untested) = settings.untested() {
        tracing::info!("settings: graphics that were not tested: {}", untested.told());
    }
    overlay::set_source(Source {
        visible,
        hud: hud::Source { shown: counter_or_notice, stamp: || hub::counter().3, draw: super::hud_picture::draw },
        panel: panel::Source { shown: hub::panel, about, folder: crate::dstorage::title_root },
        menu: menu::Source { opening: hub::opening, revision: hub::revision, draw: super::menu_picture::draw },
    })
    .map_err(|_| SOURCE_TWICE)?;
    Ok(settings)
}

/// Loads the settings file in `folder` into the hub (the
/// boot's load, without the overlay): what `enginehook prewarm` reads before
/// it opens the device as the boot does. The number of conversion threads is
/// handed on here, for every command that converts.
pub fn load(folder: &std::path::Path) -> enginehook_settings::model::Settings {
    let (settings, refused) = hub::init(folder.join(file::FILE_NAME));
    if let Some(why) = refused {
        tracing::warn!(%why, "settings: {} not used, defaults in use until saved from F10", file::FILE_NAME);
    }
    for line in enginehook_text::take_refused() {
        tracing::warn!(refusal = "language-file-text-refused", "settings: language file beside the program: {line}: the built-in text is shown");
    }
    let (wrong, unknown) = hub::take_unused();
    for wrong in wrong {
        tracing::warn!(refusal = "settings-line-unused", "settings: {}: {}", file::FILE_NAME, wrong.told());
    }
    for unknown in unknown {
        tracing::warn!(refusal = "settings-key-unknown", key = %unknown.key, line = unknown.line, "settings: {} has a key this version does not know: kept in the file, not used", file::FILE_NAME);
    }
    tracing::info!(values = %file::summary(&settings), "settings: in use");
    enginehook_d3d12::workers::choose_conversion_threads(settings.conversion_threads.map(usize::from));
    crate::max_ray_tracing::asked(&settings);
    settings
}

/// Loads NVIDIA Streamline where the settings and the build have it, before the
/// device is opened.
pub fn streamline_start() {
    use enginehook_d3d12::streamline::{Maker, start};
    let settings = hub::settings();
    let maker = match settings.frame_maker {
        enginehook_settings::model::FrameMaker::Nvidia => Maker::Nvidia,
        enginehook_settings::model::FrameMaker::Sm86 => Maker::Sm86,
        enginehook_settings::model::FrameMaker::XeMfg => Maker::XeMfg,
    };
    start(settings.streamline, maker, settings.sharp_hud, settings.starts_with_generated_frames());
}

/// Gives it the device the boot opened, and tells the settings what of it
/// cannot run here.
pub fn streamline_attach(open: &enginehook_d3d12::device::DeviceOpen) {
    use enginehook_d3d12::streamline;
    use enginehook_settings::model;
    streamline::attach(open.device());
    enginehook_d3d12::neural::set_choice(enginehook_d3d12::neural::Choice {
        on: enginehook_settings::hub::neural_rendering,
        switch: enginehook_settings::hub::switch_neural_rendering,
        look: enginehook_settings::hub::neural_look,
    });
    enginehook_d3d12::neural::begin(open.device());
    model::set_no_streamline(enginehook_settings::nvidia::Missing {
        dlss: streamline::no_dlss(),
        rays: streamline::rays::missing(),
        generation: streamline::no_generation(),
        generation_later: streamline::generation_later(),
        reflex: streamline::no_reflex(),
        neural: enginehook_d3d12::neural::missing(),
        max_rays: crate::max_ray_tracing::no_room(open.device()),
    });
    crate::max_ray_tracing::change(open, &hub::settings());
}

/// Tells the settings what the card of the device the boot opened cannot do.
/// After [`first_start`] and before `boot::install`, which reads what the
/// title is given at its init.
pub fn card_limits(open: &enginehook_d3d12::device::DeviceOpen) {
    use enginehook_settings::knobs;
    fsr4_limit(open);
    if enginehook_d3d12::device::shades_at_rates(open.device()) {
        return;
    }
    let Some(index) = knobs::by_key(knobs::VARIABLE_RATE_SHADING) else { return };
    // In the language of the settings file, read before this; the log in English.
    let why = enginehook_text::t::F10_NO_SHADING_RATE;
    if hub::title_unavailable(index, why.get(), enginehook_d3d12::device::NO_SHADING_RATE) {
        tracing::warn!(refusal = enginehook_d3d12::device::NO_SHADING_RATE, "settings: {} not applied: {}", knobs::VARIABLE_RATE_SHADING, why.english());
    }
}

/// Whether the menu may offer FSR 4. A start under FSR 4 was asked by
/// [`saved_model`], a first start by [`first_start`]; any other asks when the menu
/// first opens, and a run that never opens it loads nothing of FSR 4.
fn fsr4_limit(open: &enginehook_d3d12::device::DeviceOpen) {
    let settings = hub::settings();
    if settings.upscaler == enginehook_settings::model::Upscaler::Temporal || !hub::offers_fsr4() {
        return;
    }
    match crate::fsr4::dll_dir(&settings.fsr4_dll_dir, std::env::current_exe().ok().as_deref()) {
        Ok(dll_dir) => hub::at_first_opening(crate::fsr4::question(dll_dir, open.device(), no_fsr4)),
        Err(refusal) => tracing::info!(refusal = refusal.name(), "settings: whether the card has FSR 4 is not known"),
    }
}

/// The card has no FSR 4: the menu does not offer it.
fn no_fsr4() {
    tracing::info!(reason = enginehook_d3d12::upscale::model::CARD_UNSUPPORTED.name(), "settings: FSR 4 is not offered in the menu");
    hub::fsr4_unavailable();
}

/// Decides a first start (no settings file, or one of the launcher's with rows
/// left open) on the device the boot opened, and writes the file; nothing when
/// every row was chosen. After [`start`] and before
/// `boot::install`, which reads the display settings. Whether the card runs
/// FSR 4 INT8 Lite is the FidelityFX DLL's own answer; a DLL that cannot be
/// asked is a named refusal, not a card without FSR 4. The user's own upscaler
/// is chosen where it makes a context. Nothing is asked for a player who chose
/// an upscaler that every card runs.
pub fn first_start(open: &enginehook_d3d12::device::DeviceOpen) -> Result<(), Refusal> {
    let card = low_memory::Card { own: open.adapter().dedicated_video_memory, shared: open.info().shares_memory };
    low_memory::set_card(card);
    if !hub::first_start_due() {
        return Ok(());
    }
    let first = hub::settings().undecided;
    let monitor = enginehook_settings::monitor::pixels();
    let found = if hub::settings().asks_the_card() { Some(ask(open, monitor)?) } else { None };
    // What a card in the PC's own memory calls its own is no limit.
    let memory = (!card.shared && card.own != 0).then_some(card.own);
    let Some((settings, unsaved)) = hub::first_start_on(monitor, found, memory) else { return Ok(()) };
    if first.has(Field::LowVideoMemory) {
        tracing::info!(own_mib = card.own >> 20, shared = card.shared, on = settings.low_video_memory, "settings: low video memory follows the card");
    }
    let card = match found {
        None if !first.picture() => "the picture was chosen before",
        None => "the player's upscaler asks nothing of the card",
        Some(Found::Own) => "the user's own upscaler starts on this card",
        Some(found) => found.note().map_or("FSR 4 INT8 Lite runs on this card", enginehook_text::Text::english),
    };
    tracing::info!(?monitor, card_mib = memory.map(|bytes| bytes >> 20), chosen = %settings.scaling_summary(), values = %file::summary(&settings), "settings: first start: {card}");
    if let Some(why) = unsaved {
        tracing::warn!(%why, "settings: first start not saved, the next start decides again");
    }
    Ok(())
}

/// What is behind the FSR 4 calls on this card.
fn ask(open: &enginehook_d3d12::device::DeviceOpen, monitor: Option<(u32, u32)>) -> Result<Found, Refusal> {
    let dll_dir = crate::fsr4::dll_dir(&hub::settings().fsr4_dll_dir, std::env::current_exe().ok().as_deref())?;
    Ok(match enginehook_d3d12::upscale::model::offer(&dll_dir, open.device(), true)? {
        Offer::Shipped { lite: true } => Found::Lite,
        Offer::Shipped { lite: false } => Found::Nothing,
        Offer::Nothing => {
            no_fsr4();
            Found::Nothing
        }
        Offer::Own => try_own(open, monitor)?,
    })
}

/// Stops before the preparation when the card does not run FSR 4 or its saved
/// model ([`crate::fsr4::stop_unless_the_model_runs`]). After [`first_start`];
/// a starting game's preparation in a process of its own asks before its work.
pub fn saved_model(open: &enginehook_d3d12::device::DeviceOpen) -> Result<(), Refusal> {
    if hub::settings().upscaler == enginehook_settings::model::Upscaler::Dlss {
        if let Some(why) = enginehook_d3d12::streamline::no_dlss() {
            tracing::warn!(refusal = crate::fsr4::dlss::MISSING.name(), "settings: DLSS is chosen and cannot run: {why}: no upscaler for this run");
            hub::without_dlss(why);
        }
        return Ok(());
    }
    if let Some(choice) = crate::fsr4::of_settings(&hub::settings())? {
        crate::fsr4::stop_unless_the_model_runs(&choice, open.device());
    }
    Ok(())
}

/// Whether the user's own upscaler makes a context at the sizes a first start
/// would give it: the menu's own question ([`crate::fsr4::check`]).
fn try_own(open: &enginehook_d3d12::device::DeviceOpen, monitor: Option<(u32, u32)>) -> Result<Found, Refusal> {
    let mut settings = hub::settings();
    settings.decide(monitor, Some(Found::Own));
    let Some(choice) = crate::fsr4::of_settings(&settings)? else { return Ok(Found::OwnRefused) };
    Ok(match crate::fsr4::check(&choice, None, open.device(), settings.render_size(), settings.output_size()) {
        Ok(()) => Found::Own,
        Err(refusal) => {
            tracing::warn!(refusal = refusal.name(), "settings: first start: the user's own upscaler did not start");
            Found::OwnRefused
        }
    })
}

/// The settings' side of the performance panel (its worker, once a second),
/// for an output of this size on a monitor at this Windows scaling.
fn about(output: (u32, u32), windows: f32) -> panel::figures::About {
    use enginehook_settings::model::{PresentMode, Upscaler};
    let settings = hub::running();
    let percent = settings.render_percent();
    panel::figures::About {
        render: settings.render_size(),
        output: settings.output_size(),
        upscaler: match settings.upscaler {
            Upscaler::Native => "Native".to_owned(),
            Upscaler::Rockstar => format!("Rockstar TAA {percent}%"),
            Upscaler::Temporal if enginehook_settings::model::own_upscaler() => format!("Your upscaler {percent}%"),
            Upscaler::Temporal => format!("FSR 4 {percent}%"),
            Upscaler::Dlss if enginehook_d3d12::streamline::rays::makes() && enginehook_d3d12::streamline::raw::runs() => format!("RR MAX {percent}%"),
            Upscaler::Dlss if enginehook_d3d12::streamline::rays::makes() => format!("DLSS RR {percent}%"),
            // Asked for, but the last picture was plain DLSS's: a menu, a load, or the log says why.
            Upscaler::Dlss if hub::ray_reconstruction().is_some() => format!("DLSS {percent}% RR waits"),
            Upscaler::Dlss => format!("DLSS {percent}%"),
        } + &if enginehook_d3d12::streamline::generation::generating() { format!(" + {}x", hub::generated_frames() + 1) } else { String::new() }
            + match enginehook_d3d12::neural::stands() {
                enginehook_d3d12::neural::Stands::Off => "",
                enginehook_d3d12::neural::Stands::Waits => " DLSS 5 waits",
                enginehook_d3d12::neural::Stands::Works => " + DLSS 5",
                enginehook_d3d12::neural::Stands::Refused => " DLSS 5 refused",
            },
        vsync: settings.present == PresentMode::Vsync,
        wanted: enginehook_settings::hud::panel_scale(output, windows, settings.counter_size),
        margin: enginehook_settings::hud::margin(output, windows),
        far: (settings.overlay_corner.right(), settings.overlay_corner.bottom()),
    }
}

/// The menu, the counter or the panel shows, shaders are compiling or
/// translating (on the title's own frames too, until the work ended), the lane
/// draws a loading frame, the frame log has a sign up, or an achievement was just unlocked. With none of them: a
/// few relaxed loads and no clock.
fn visible() -> bool {
    hub::visible() || compiling_or_lingering() || overlay::stalled_ms().is_some() || frame_log::shows() || unlocked::shows()
}

/// Whether the small counter is on or a notice is up (the loading frame's
/// apart: the backend knows it). Asked only while [`visible`].
fn counter_or_notice() -> bool {
    hub::counter().0.counter().is_some() || compiling_or_lingering() || frame_log::shows() || unlocked::shows()
}

/// How long the compile notice stays up after the last compile ended: in
/// play the title compiles an area's pipelines in short bursts, and a line
/// that shows only while one is in flight flickers too briefly to read.
pub const LINGER: Duration = Duration::from_secs(5);

/// Milliseconds since [`EPOCH`] at the last present that saw compiling work
/// (0: never).
static LAST_ACTIVE_MS: AtomicU64 = AtomicU64::new(0);
static EPOCH: OnceLock<Instant> = OnceLock::new();

fn now_ms() -> u64 {
    // +1: a stamp is never 0, the "never" value.
    EPOCH.get_or_init(Instant::now).elapsed().as_millis() as u64 + 1
}

/// Whether shaders are compiling now, or stopped less than [`LINGER`] ago.
fn compiling_or_lingering() -> bool {
    if compile_progress::active() {
        LAST_ACTIVE_MS.store(now_ms(), Relaxed);
        return true;
    }
    // The clock is read only while a notice of it may still be up.
    let last = LAST_ACTIVE_MS.load(Relaxed);
    if last == 0 {
        return false;
    }
    if lingers(last, now_ms()) {
        return true;
    }
    // A compile that started meanwhile wrote its own time: that one stays.
    let _ = LAST_ACTIVE_MS.compare_exchange(last, 0, Relaxed, Relaxed);
    false
}

/// What the port has to say now, in the order it is shown from the counter
/// on: the loading frame's silence (`stalled_ms`, 0 on the title's own
/// frames), the shaders, the frame log, the achievements. On the counter's worker.
pub(super) fn notices(stalled_ms: u32, out: &mut Vec<Notice>) {
    out.clear();
    if stalled_ms != 0 {
        out.push(Notice::Loading { seconds: stalled_ms / 1000 });
    }
    out.extend(compile_notice(&compile_progress::snapshot(), || lingers(LAST_ACTIVE_MS.load(Relaxed), now_ms())));
    if frame_log::shows() {
        out.extend(frame_log::sign().map(|sign| match sign {
            frame_log::Sign::Recording(seconds) => Notice::Recording { seconds },
            frame_log::Sign::Saved(name) => Notice::Saved(name),
            frame_log::Sign::Refused => Notice::NotSaved,
        }));
    }
    unlocked::notices(out);
}

/// The shaders' notice for the counts `s`: what is left of the work listed
/// before play, else the pipelines the title waits for, else, for a while
/// after the last of them (`lingers`), that they are ready.
pub fn compile_notice(s: &compile_progress::Snapshot, lingers: impl FnOnce() -> bool) -> Option<Notice> {
    let left = s.queued.saturating_sub(s.queued_done);
    if left > 0 {
        Some(Notice::Compiling { left, of: s.queued })
    } else if s.in_flight > 0 {
        Some(Notice::Pipelines { making: s.in_flight })
    } else {
        lingers().then_some(Notice::Ready)
    }
}

/// Whether a last activity at `last` (0: never) still shows at `now`.
pub fn lingers(last: u64, now: u64) -> bool {
    last != 0 && now.saturating_sub(last) < LINGER.as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::{LINGER, Notice, compile_notice, lingers};
    use enginehook_d3d12::pipeline::prepare::compile_progress::Snapshot;

    #[test]
    fn the_shaders_notice_says_the_work_that_counts() {
        let idle = Snapshot::default();
        assert_eq!(compile_notice(&idle, || false), None);
        assert_eq!(compile_notice(&idle, || true), Some(Notice::Ready), "for a while after the last one");
        let listed = Snapshot { queued: 100, queued_done: 40, in_flight: 2, walk_in_flight: 5, ..idle };
        assert_eq!(compile_notice(&listed, || true), Some(Notice::Compiling { left: 60, of: 100 }));
        let asked = Snapshot { in_flight: 3, done: 7, ..idle };
        assert_eq!(compile_notice(&asked, || true), Some(Notice::Pipelines { making: 3 }));
    }

    #[test]
    fn the_compile_notice_lingers_after_the_last_compile() {
        let linger = LINGER.as_millis() as u64;
        assert!(!lingers(0, 10), "never compiled: nothing shows");
        assert!(lingers(100, 100));
        assert!(lingers(100, 100 + linger - 1));
        assert!(!lingers(100, 100 + linger));
    }
}
