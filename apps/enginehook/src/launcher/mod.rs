//! The launcher: the window a double click on `enginehook.exe` opens. It asks
//! for the game's folder, shows the settings that matter before a start, and
//! starts the game as a process of its own (`enginehook.exe play`).
//!
//! - [`app`]: the state and what can be done to it, without a window. The
//!   settings live in the files the game reads: `enginehook-settings.ini`
//!   (`enginehook_settings`, the F10 menu's), `enginehook.toml` (the folders,
//!   `enginehook_host::config::file`), `enginehook-settings.txt` ([`pads`]) and
//!   `enginehook-keys.ini` ([`keys`]).
//! - [`pages`], [`scene`], [`ui`]: the frame and the pages as data, and the
//!   input of mouse, keyboard and pad ([`pad`], [`hints`]).
//! - [`guide`], [`pc`]: the first start, led. [`browse`]: the list of folders
//!   for a pad.
//! - [`mods`]: the page of the installed mods, with its switches.
//! - [`achievements`]: the page of what was unlocked in the game.
//! - [`words`]: every text the launcher's own pages show, in one place.
//! - [`window`], [`canvas`], [`dialogs`]: Win32.
//! - [`session`], [`page_prepare`]: the preparation before play, done by the
//!   child and shown here. [`progress_window`] shows the same page for a child
//!   the launcher did not start.
//!
//! While the game runs the window is gone and this process sleeps on the
//! game's handle: no timer, no message loop, nothing drawn.

mod achievements;
mod app;
mod browse;
mod canvas;
pub(crate) mod child;
mod dialogs;
mod disk;
mod downloads;
mod driver_cache;
mod game_folder;
mod guide;
mod hints;
mod keys;
mod last_error;
mod mods;
mod old_shaders;
mod options;
mod pad;
mod page_download;
mod page_play;
mod page_prepare;
mod page_settings;
mod pads;
mod pages;
mod palette;
mod pc;
pub(crate) mod progress_window;
mod repack;
mod scene;
mod screen;
pub(crate) mod session;
mod ui;
mod window;
mod words;

use anyhow::Result;

use app::App;
use child::Ended;
use window::End;

/// Shows the launcher; comes back when it was closed or the game has ended
/// well. A game that fails brings the window back with the reason, a benchmark
/// with its result.
pub(crate) fn run() -> Result<()> {
    if crate::play::console_is_ours() {
        // SAFETY: the console the double click opened; nothing prints here.
        unsafe { windows_sys::Win32::System::Console::FreeConsole() };
    }
    // The automatic frame cap shows its number for the main monitor.
    enginehook_d3d12::present::monitor::read_main();
    let mut app = App::load();
    if let Ok(config) = &app.config {
        crate::developer_mode::at_the_launcher(config);
    }
    loop {
        let End::Started(running) = window::show(app).inspect_err(message)? else { return Ok(()) };
        // The benchmark comes back with its result, a game does not.
        let benchmark = (running.kind == session::Kind::Benchmark).then(|| App::load().newest_result());
        let started = running.kind;
        let ended = running.wait();
        app = App::load();
        app.started = started;
        match (ended, benchmark) {
            (Ended::Failed(failure), _) => app.failure = Some(failure),
            (Ended::Normal, Some(before)) => app.benchmark_ended(before),
            (Ended::Normal, None) => return Ok(()),
        }
    }
}

/// Gives the options file, which the launcher and the game read, what it lacks
/// ([`pads::PadFile::complete`]).
pub(crate) fn complete_options(config: &enginehook_host::Config) -> Result<()> {
    pads::PadFile::complete(&config.settings_dir().join(enginehook_host::layout::LAUNCHER_SETTINGS))
}

/// The player's control options, for a game that was not started from the
/// window: it reads them from its environment. What that holds already wins.
pub(crate) fn controls_from_file(config: &enginehook_host::Config) {
    let file = config.settings_dir().join(enginehook_host::layout::LAUNCHER_SETTINGS);
    let options = pads::PadFile::load(&file).map(|f| f.for_the_game()).unwrap_or_default();
    for (key, value) in options {
        // SAFETY: the start of the program, before its threads.
        unsafe { std::env::set_var(key, value) };
    }
}

/// The files of a card's maker that a start without the launcher needs, before
/// the game begins. One that does not get them goes on, and says in its log or
/// at its end what is missing.
pub(crate) fn files_first(config: &enginehook_host::Config) {
    use enginehook_settings::file;
    let Ok(settings) = file::load(&config.settings_dir().join(file::FILE_NAME)) else { return };
    // Whose files are of use: a card that is refused is told of by the game's start.
    let _ = enginehook_adapter::device::recognise();
    for maker in downloads::needed(None, &settings) {
        println!("{}", words::download_what(maker));
        if let Err(why) = downloads::fetch_in_console(maker) {
            println!("  {why}");
        }
    }
}

/// The last resort when there is no window to write in.
pub(crate) fn message(error: &anyhow::Error) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW};
    let text = canvas::wide(&format!("{error:#}"));
    // SAFETY: terminated texts that outlive the call.
    unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), canvas::wide("EngineHook").as_ptr(), MB_ICONERROR) };
}
