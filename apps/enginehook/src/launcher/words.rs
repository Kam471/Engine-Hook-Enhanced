//! Every text the launcher's own pages show, in one place: one function a
//! text, named by where it stands, called while a page is built. English
//! only; a later system for other languages changes the inside of these
//! functions and nothing else.
//!
//! Not here, because they are shared with the game's own menu or are not for
//! translation: the settings' names and help (`enginehook_settings`), the
//! names of keys and actions (`enginehook_keys::bindings`), the names of the
//! preparation's steps (`crate::progress`), log lines and the names of stops.
//! The texts of the files this change did not rewrite (`game_folder`, `disk`,
//! `driver_cache`, `old_shaders`, `last_error`, `options`, `pads`,
//! `page_prepare`, `app`) are still in those files. The Mods and the
//! Achievements page have their own files of this kind, `mods/words.rs` and
//! `achievements/words.rs`; what is said about a mod is the mods crate's
//! (`enginehook_mods::texts`), the same as in the game's log. What is said of the
//! converted files packed again is in the language files already (`enginehook_text`).
//!
//! `room: N` on a function: the place holds about N letters at its size.

use std::fmt::Display;

use enginehook_host::layout;
use enginehook_settings::low_memory::Card;
use enginehook_settings::model::{Field, Settings};
use enginehook_text::{Arg, m, t};

use super::downloads::Maker;

pub(super) fn program_name() -> &'static str {
    "EngineHook"
}

// The rail.

/// room: 22
pub(super) fn rail_play() -> &'static str {
    "Play"
}

pub(super) fn rail_settings() -> &'static str {
    "SETTINGS"
}

/// room: 22
pub(super) fn search_field() -> &'static str {
    "Search the settings"
}

/// The last entry of the list of upscalers. room: 28
pub(super) fn upscaler_guide_entry() -> &'static str {
    "XeSS, others: read the guide"
}

/// Under the settings, once the guide is open.
pub(super) fn upscaler_guide_open() -> &'static str {
    "XeSS and others are not part of EngineHook: you add them yourself. The guide that opened in Notepad says how."
}

/// The page that stands in place of all others while files come. room: 60
pub(super) fn download_title(failed: bool) -> &'static str {
    if failed { "The download did not work" } else { "Getting the files this option needs" }
}

pub(super) fn download_intro() -> &'static str {
    "They are not part of EngineHook and come from their makers' own GitHub pages, under their licences. This is done once: they are kept beside the program."
}

/// What `maker`'s files are for.
pub(super) fn download_what(maker: Maker) -> &'static str {
    match maker {
        Maker::Nvidia => "NVIDIA: DLSS, Ray Reconstruction and frame generation (58 MB)",
        Maker::XeMfg => "XeMFG: MFG Unlocker with Intel XeSS frames (20 MB)",
        Maker::Sm86 => "SM86: frames for RTX 20, 30 and 40 cards (144 MB)",
        Maker::Amd => "AMD: FSR 4 (58 MB)",
    }
}

pub(super) fn download_goes_on(starts: bool) -> &'static str {
    if starts { "The game starts when everything is here." } else { "Your choice is taken when everything is here." }
}

pub(super) fn download_leaves(starts: bool) -> &'static str {
    if starts {
        "Check the internet connection and try again. Or go back, choose another upscaler or turn frame generation off, and press Play."
    } else {
        "Check the internet connection and try again. Or go back: your settings are as they were before."
    }
}

pub(super) fn download_cancelled(starts: bool) -> &'static str {
    if starts { "The game was not started. Press Play to get the files, or choose another option." } else { "Nothing was changed. The option needs these files: choose it again to get them." }
}

// Buttons that stand in more than one place. room: 12 each.

/// room: 10
pub(super) fn button_try_again() -> &'static str {
    "Try again"
}

pub(super) fn button_dismiss() -> &'static str {
    "Dismiss"
}

pub(super) fn button_open_log() -> &'static str {
    "Open log"
}

pub(super) fn button_open_file() -> &'static str {
    "Open file"
}

pub(super) fn button_copy() -> &'static str {
    "Copy"
}

pub(super) fn button_choose() -> &'static str {
    "Choose..."
}

/// room: 9
pub(super) fn button_change() -> &'static str {
    "Change"
}

pub(super) fn button_change_folder() -> &'static str {
    "Change..."
}

pub(super) fn button_default() -> &'static str {
    "Default"
}

pub(super) fn button_cancel() -> &'static str {
    "Cancel"
}

/// room: 14
pub(super) fn button_start_anyway() -> &'static str {
    "Start anyway"
}

/// room: 22
pub(super) fn button_back_to_defaults() -> &'static str {
    "Back to the defaults"
}

pub(super) fn button_delete() -> &'static str {
    "Delete"
}

/// room: 7
pub(super) fn button_reset() -> &'static str {
    "Reset"
}

/// room: 7
pub(super) fn button_no_key() -> &'static str {
    "No key"
}

pub(super) fn button_show() -> &'static str {
    "Show"
}

pub(super) fn button_hide() -> &'static str {
    "Hide"
}

/// room: 12
pub(super) fn button_close() -> &'static str {
    "Close"
}

pub(super) fn button_back() -> &'static str {
    "Back"
}

/// room: 20
pub(super) fn button_next() -> &'static str {
    "Next"
}

/// room: 18
pub(super) fn button_use_defaults() -> &'static str {
    "Use the defaults"
}

// The Play page.

/// room: 16
pub(super) fn play_button() -> &'static str {
    "Play"
}

pub(super) fn play_head_ready() -> &'static str {
    "Ready to play"
}

/// room: 40
pub(super) fn untested_title() -> &'static str {
    "Warning: settings nobody tested"
}

/// `preset` when the graphics are all of one. room: 240
pub(super) fn untested_text(count: usize, preset: Option<&str>) -> String {
    let tested = enginehook_settings::untested::TESTED.label();
    let differ = match count {
        1 => format!("1 graphics setting differs from {tested}, the only tested set"),
        _ => format!("{count} graphics settings differ from {tested}, the only tested set"),
    };
    let which = preset.map_or_else(|| format!("{differ}."), |preset| format!("{preset} is experimental: {differ}."));
    format!("{which} They can break the picture, cost many frames or crash the game. \"{}\" changes only these, then starts the game.", button_back_to_defaults())
}

pub(super) fn play_head_no_folder() -> &'static str {
    "Where is your copy of the game?"
}

pub(super) fn play_head_checking() -> &'static str {
    "Checking the game folder"
}

pub(super) fn play_head_bad_config() -> &'static str {
    "A settings file needs a correction"
}

pub(super) fn play_state_ready(streams: bool) -> &'static str {
    if streams {
        "The game is prepared, its own files are read while you play"
    } else {
        "The game's files are converted: it starts without that wait"
    }
}

pub(super) fn play_state_first() -> &'static str {
    "The first start prepares the game before it opens. It takes long, once"
}

pub(super) fn play_state_short() -> &'static str {
    "Not enough free space for the first preparation: see Game files below"
}

pub(super) fn play_state_checking_drive() -> &'static str {
    "Checking the drive"
}

/// room: 20
pub(super) fn benchmark_button() -> &'static str {
    "Benchmark"
}

/// room: 20
pub(super) fn prepare_button() -> &'static str {
    "Prepare now"
}

/// room: 20
pub(super) fn open_logs_button() -> &'static str {
    "Open logs folder"
}

/// room: 20
pub(super) fn open_data_button() -> &'static str {
    "Open data folder"
}

pub(super) fn failure_no_reason() -> &'static str {
    "The log does not name a reason."
}

pub(super) fn failure_no_log() -> &'static str {
    "It ended before it wrote a log."
}

pub(super) fn misplaced_title() -> &'static str {
    "Error: the data folder cannot be there"
}

pub(super) fn benchmark_result() -> &'static str {
    "Benchmark result"
}

pub(super) fn benchmark_not_valid() -> &'static str {
    "Benchmark not valid"
}

pub(super) fn config_unusable() -> String {
    format!("Error: {} cannot be used", layout::CONFIG)
}

pub(super) fn game_folder_title() -> &'static str {
    "Game folder"
}

/// room: 12
pub(super) fn browse() -> &'static str {
    "Browse..."
}

/// room: 9
pub(super) fn browse_first() -> &'static str {
    "Browse"
}

/// Why a folder is locked, then what its state means.
pub(super) fn locked_then(why: &str, detail: &str) -> String {
    format!("{why}. {detail}")
}

pub(super) fn picture_title() -> &'static str {
    "Display"
}

pub(super) fn summary_frame_cap(value: impl Display) -> String {
    format!("Frame cap: {value}")
}

pub(super) fn summary_screen(value: impl Display) -> String {
    format!("Screen: {value}")
}

pub(super) fn summary_quality(value: impl Display) -> String {
    format!("Quality: {value}")
}

/// In place of the sizes, while a row of the picture is open.
pub(super) fn summary_open() -> &'static str {
    "Resolution and upscaler: what you left open is chosen at the next start"
}

/// The value of a row of the picture that nobody has chosen.
pub(super) fn the_game_chooses() -> &'static str {
    "The game chooses"
}

pub(super) fn the_game_chooses_help() -> &'static str {
    "Chosen at the next start of the game, for your monitor and graphics card"
}

pub(super) fn settings_not_used() -> &'static str {
    "Settings file not used"
}

pub(super) fn settings_not_used_detail() -> &'static str {
    "It has a mistake: the game would start with the defaults. The settings pages say where."
}

/// Under settings that no file holds yet.
pub(super) fn first_note() -> &'static str {
    "Chosen for this monitor at the first start"
}

pub(super) fn files_title() -> &'static str {
    "Game files"
}

pub(super) fn files_title_first() -> &'static str {
    "First start"
}

pub(super) fn checking_drive() -> &'static str {
    "Checking the drive"
}

pub(super) fn not_enough_space() -> &'static str {
    "Not enough free space"
}

pub(super) fn first_start_takes_long(streams: bool) -> &'static str {
    if streams {
        "It takes a while: the shaders are translated. You can stop it and go on at the next start."
    } else {
        "It takes long: the files are converted and the shaders translated. You can stop it and go on at the next start."
    }
}

/// room: 14
pub(super) fn clean_now() -> &'static str {
    "Clean now"
}

/// room: 14
pub(super) fn clean_cache() -> &'static str {
    "Clean cache"
}

// The settings.

pub(super) fn topic_not_supported() -> &'static str {
    "No effect"
}

pub(super) fn settings_file_not_used(file: &str) -> String {
    format!("Error: {file} is not used")
}

pub(super) fn settings_correct_or_defaults() -> &'static str {
    "Correct it, or start again with the defaults."
}

/// room: 30
pub(super) fn go_to(setting: &str) -> String {
    format!("Go to {setting}")
}

/// room: 20
pub(super) fn delete_old_shaders() -> &'static str {
    "Delete old shaders"
}

/// room: 34
/// In the row of the custom resolution, before the first digit. room: 26
pub(super) fn type_a_size() -> &'static str {
    "type it, as 3840x1920"
}

pub(super) fn size_not_taken(text: &str, why: &str) -> String {
    format!("{text} is not taken: {why}")
}

pub(super) fn size_needs_upscaler(text: &str) -> String {
    format!("{text} is not taken: the game would render wider than 4096. Choose an upscaler and a lower render scale first")
}

pub(super) fn hint_type() -> &'static str {
    "Type a size"
}

pub(super) fn hint_take() -> &'static str {
    "Take it"
}

pub(super) fn press_a_key() -> &'static str {
    "Press a key, Esc to leave it"
}

/// room: 20
pub(super) fn press_again() -> &'static str {
    "Press again to do it"
}

pub(super) fn error_then(text: &str) -> String {
    format!("Error: {text}")
}

pub(super) fn settings_foot_first() -> String {
    format!("{}. A change is saved at once and keeps the other settings.", first_note())
}

pub(super) fn settings_foot() -> &'static str {
    "Changes are saved at once and hold from the next start of the game. The Delete key puts a row back to its default."
}

pub(super) fn key_not_readable() -> &'static str {
    "The game cannot read that key."
}

// The bar of hints. room: 14 each.

pub(super) fn key_enter() -> &'static str {
    "Enter"
}

pub(super) fn key_escape() -> &'static str {
    "Esc"
}

pub(super) fn key_delete() -> &'static str {
    "Del"
}

pub(super) fn hint_move() -> &'static str {
    "Move"
}

pub(super) fn hint_choose() -> &'static str {
    "Choose"
}

pub(super) fn hint_open() -> &'static str {
    "Open"
}

pub(super) fn hint_close() -> &'static str {
    "Close"
}

pub(super) fn hint_back() -> &'static str {
    "Back"
}

pub(super) fn hint_leave() -> &'static str {
    "Leave it"
}

pub(super) fn hint_up() -> &'static str {
    "Folder above"
}

pub(super) fn hint_take_folder() -> &'static str {
    "This folder"
}

pub(super) fn hint_themes() -> &'static str {
    "Themes"
}

pub(super) fn hint_theme() -> &'static str {
    "Other page"
}

pub(super) fn hint_change() -> &'static str {
    "Change"
}

pub(super) fn hint_list() -> &'static str {
    "All values"
}

pub(super) fn hint_switch() -> &'static str {
    "Switch"
}

pub(super) fn hint_new_key() -> &'static str {
    "New key"
}

pub(super) fn hint_default() -> &'static str {
    "Default"
}

pub(super) fn hint_no_key() -> &'static str {
    "No key"
}

pub(super) fn hint_full_screen() -> &'static str {
    "Full screen"
}

// The list of folders for a pad.

pub(super) fn browse_title_game() -> &'static str {
    "Choose the folder that holds game_scarlett_master.exe"
}

pub(super) fn browse_title_data() -> &'static str {
    "Choose the data folder"
}

pub(super) fn browse_title_game_data() -> &'static str {
    "Choose the game data folder"
}

pub(super) fn browse_drives() -> &'static str {
    "The drives of this PC"
}

pub(super) fn browse_up() -> &'static str {
    "..  (the folder above)"
}

/// room: 20
pub(super) fn browse_game_here() -> &'static str {
    "The game is here"
}

pub(super) fn browse_unreadable() -> &'static str {
    "This folder cannot be read"
}

pub(super) fn browse_empty() -> &'static str {
    "No folders in here."
}

/// room: 32
pub(super) fn browse_take() -> &'static str {
    "Choose this folder"
}

/// room: 32
pub(super) fn browse_take_game() -> &'static str {
    "Choose this folder: game found"
}

// The first start's guide.

pub(super) fn guide_title() -> &'static str {
    "FIRST START"
}

/// room: 18
pub(super) fn guide_step_folder() -> &'static str {
    "Game folder"
}

/// room: 18
pub(super) fn guide_step_pc() -> &'static str {
    "This PC"
}

/// room: 18
pub(super) fn guide_step_files() -> &'static str {
    "Game files"
}

/// room: 18
pub(super) fn guide_step_prepare() -> &'static str {
    "Preparation"
}

pub(super) fn guide_step_of(step: usize, steps: usize) -> String {
    format!("Step {step} of {steps}")
}

/// room: 18
pub(super) fn guide_skip() -> &'static str {
    "Go to Settings"
}

pub(super) fn guide_folder_intro() -> &'static str {
    "EngineHook runs your own copy of the game. Choose the folder that holds game_scarlett_master.exe: it is only read, nothing in it is changed."
}

pub(super) fn guide_folder_drop() -> &'static str {
    "You can also write the path, or drop the folder on this window."
}

pub(super) fn guide_pc_intro() -> &'static str {
    "What the game needs, and what was found here. Nothing is changed on this page."
}

pub(super) fn guide_files_intro() -> &'static str {
    "How should the game's files be kept? Choose one to go on. You can change it later under Settings > Preparation > Game files."
}

pub(super) fn guide_files_full() -> &'static str {
    "Full copy (recommended)"
}

pub(super) fn guide_files_full_text() -> &'static str {
    "Uses about 190 GB. The first start takes long. Your processor has the least work while you play."
}

pub(super) fn guide_files_save() -> &'static str {
    "Save space"
}

pub(super) fn guide_files_save_text() -> &'static str {
    "Uses up to 8 GB. The first start is shorter. Your processor works harder while you play, and textures can get sharp later when you drive fast."
}

pub(super) fn guide_files_free(free: u64) -> String {
    format!("{free} GB free on the drive of the game data folder")
}

pub(super) fn guide_files_short(missing: u64) -> String {
    format!("The drive of the game data folder is {missing} GB short for the full copy.")
}

pub(super) fn guide_prepare_intro() -> &'static str {
    "Before the first game the files and shaders are made ready for this PC. This happens once; later starts only do what a new version needs."
}

pub(super) fn guide_prepare_running() -> &'static str {
    "This happens once. You can stop at any time and go on later: what is done is kept."
}

pub(super) fn guide_prepare_files(streams: bool) -> &'static str {
    if streams {
        "The game's own files are looked through. They are read while you play."
    } else {
        "The game's files are converted into the game data folder, about 190 GB."
    }
}

pub(super) fn guide_prepare_shaders() -> &'static str {
    "The shaders are translated and compiled for this graphics card."
}

pub(super) fn guide_prepare_once() -> &'static str {
    "It takes long, about 45 minutes on a fast PC and more on a slower one, and it happens once."
}

pub(super) fn guide_prepare_stop() -> &'static str {
    "You can stop it and close the window: the next start goes on from there."
}

/// room: 26
pub(super) fn guide_prepare_button() -> &'static str {
    "Start the preparation"
}

/// room: 30 each.
pub(super) fn pc_card() -> &'static str {
    "Graphics card"
}

pub(super) fn pc_card_features() -> &'static str {
    "Ray tracing and Resizable BAR"
}

pub(super) fn pc_processor() -> &'static str {
    "Processor"
}

pub(super) fn pc_memory() -> &'static str {
    "Memory"
}

pub(super) fn pc_memory_short(have: u64, wanted: u64) -> String {
    format!("Memory and page file are {have} GB together. The game can need more and would then close without a message. Let Windows manage the page file's size and keep room on its drive, or set one so that both make {wanted} GB. You can go on.")
}

pub(super) fn pc_space() -> &'static str {
    "Free space for the game data"
}

pub(super) fn pc_looking() -> &'static str {
    "Looking"
}

pub(super) fn pc_card_unknown() -> &'static str {
    "Windows does not name it"
}

pub(super) fn pc_at_the_start() -> &'static str {
    "Checked when the game starts, which names what is missing"
}

pub(super) fn pc_processor_good() -> &'static str {
    "Has what the program needs (AVX2)"
}

pub(super) fn pc_processor_bad() -> &'static str {
    "Too old (no AVX2)"
}

pub(super) fn pc_processor_old() -> &'static str {
    "The processor is too old for the game: it needs one with AVX2 (Intel Haswell, AMD Zen or newer). Nothing here can change that."
}

/// `stop`: the stop's name with which the game would refuse the card.
pub(super) fn pc_card_refused(stop: &str) -> String {
    super::last_error::words_of(stop).map_or_else(|| format!("The game would not start on this graphics card ({stop})."), str::to_owned)
}

pub(super) fn sets_without_a_card(stop: &str) -> String {
    format!("The program does not run on this graphics card ({stop}), so it has no shader sets here")
}

pub(super) fn gigabytes(count: u64) -> String {
    format!("{count} GB")
}

pub(super) fn pc_space_done(streams: bool) -> &'static str {
    if streams {
        "The game is prepared already"
    } else {
        "The game's files are converted already"
    }
}

pub(super) fn pc_space_found(free: u64, needed: u64) -> String {
    format!("{free} GB free, about {needed} GB needed")
}

pub(super) fn pc_space_unknown(needed: u64) -> String {
    format!("About {needed} GB needed; the drive does not say what is free")
}

pub(super) fn pc_space_short(missing: u64) -> String {
    format!("The drive of the game data folder is {missing} GB short. Free that much on it, or put the folder on another drive. You can go on, but the preparation would stop when the drive is full.")
}

/// room: 26
pub(super) fn pc_space_button() -> &'static str {
    "Choose another folder"
}

// The page of the preparation: why it takes long, the processors it may use,
// what holds it back.

/// room: 28
pub(super) fn why_button() -> &'static str {
    t::LAUNCHER_WHY_BUTTON.get()
}

pub(super) fn why_title() -> &'static str {
    t::LAUNCHER_WHY_TITLE.get()
}

/// A line of its own each.
pub(super) fn why_text() -> [&'static str; 4] {
    [
        "It makes the game stutter less. The textures, models and shaders of the game are put in the form your PC reads fastest. What is ready before you play does not have to be made while you play.",
        "The game's own files cannot be given out, so nobody can send you the finished result. It is made here, on your PC, from your copy of the game.",
        "There is a lot of it: about 190 GB of files, then many thousands of shaders. How long it takes depends on your processor and your disk.",
        "The long part happens once. Later starts redo only what an update changed.",
    ]
}

/// room: 24
pub(super) fn processors_title() -> &'static str {
    "Processor use"
}

/// The four answers. room: 12 each.
pub(super) fn processors_quarter() -> &'static str {
    "A quarter"
}

pub(super) fn processors_half() -> &'static str {
    "Half"
}

pub(super) fn processors_automatic() -> &'static str {
    "Automatic"
}

pub(super) fn processors_all() -> &'static str {
    "All"
}

/// Before the first figures.
pub(super) fn measuring() -> &'static str {
    "Measuring what limits the speed"
}

/// room: 80 each, and the same for the advice under them.
pub(super) fn limited_by_processor() -> &'static str {
    "The processor limits the speed now"
}

pub(super) fn limited_by_processor_more() -> &'static str {
    "All it may use is at work. Give it more above to go faster."
}

pub(super) fn limited_by_processor_all() -> &'static str {
    "All it may use is at work. Other programs still go first."
}

pub(super) fn limited_by_disk(drive: Option<char>) -> String {
    drive.map_or_else(|| "The disk limits the speed now".to_owned(), |letter| format!("Disk {letter} limits the speed now"))
}

pub(super) fn limited_by_disk_advice() -> &'static str {
    "The processor waits for it. Copies and downloads on this disk slow the work down."
}

pub(super) fn limited_by_memory() -> &'static str {
    "Free memory limits the speed now"
}

pub(super) fn limited_by_memory_advice(shaders: u16) -> String {
    match shaders {
        1 => "It has room for 1 shader at a time. Close other programs to go faster.".to_owned(),
        _ => format!("It has room for {shaders} shaders at a time. Close other programs to go faster."),
    }
}

pub(super) fn limited_by_programs() -> &'static str {
    "Other programs limit the speed now"
}

pub(super) fn limited_by_programs_advice() -> &'static str {
    "They use the processor, and this work lets them go first. Close them to go faster."
}

pub(super) fn limited_by_both() -> &'static str {
    "The processor and the disk limit the speed in turn"
}

pub(super) fn limited_by_both_advice() -> &'static str {
    "Each is busy for more than half of the time."
}

pub(super) fn limited_by_other() -> &'static str {
    "Something else limits the speed now"
}

pub(super) fn limited_by_other_advice() -> &'static str {
    "Not the processor, the disk or the memory: this part has to wait or goes one by one."
}

pub(super) fn limited_by_other_unmeasured() -> &'static str {
    "Not the processor or the memory. The disk cannot be measured on this PC."
}

/// `used` in tenths. room: 40
pub(super) fn processors_used(used: u32, usable: u32) -> String {
    format!("Processor: {}.{} of {usable} busy", used / 10, used % 10)
}

/// room: 50 each.
pub(super) fn disk_used(drive: Option<char>, busy: u8, read: u64, written: u64) -> String {
    let name = drive.map_or_else(|| "Disk".to_owned(), |letter| format!("Disk {letter}"));
    format!("{name}: {busy}% busy, reads {}, writes {}", a_second(read), a_second(written))
}

pub(super) fn disk_not_measured() -> &'static str {
    "Disk: not measured"
}

fn a_second(bytes: u64) -> String {
    match bytes / 1_000_000 {
        mb @ 0..1000 => format!("{mb} MB/s"),
        mb => format!("{}.{} GB/s", mb / 1000, mb / 100 % 10),
    }
}

// The converted files packed again.

pub(super) fn repack_title() -> &'static str {
    t::LAUNCHER_REPACK_TITLE.get()
}

pub(super) fn repack_intro() -> &'static str {
    t::LAUNCHER_REPACK_INTRO.get()
}

pub(super) fn repack_work() -> &'static str {
    t::LAUNCHER_REPACK_WORK.get()
}

pub(super) fn repack_checking() -> &'static str {
    t::LAUNCHER_REPACK_CHECKING.get()
}

pub(super) fn repack_reclaiming() -> &'static str {
    t::LAUNCHER_REPACK_RECLAIMING.get()
}

pub(super) fn repack_getting_ready() -> &'static str {
    t::LAUNCHER_REPACK_GETTING_READY.get()
}

/// Of MiB, in GB with one decimal.
pub(super) fn repack_done(done: u64, total: u64) -> String {
    let gb = |mib: u64| Arg::Decimal(mib as f64 / 1024.0, 1);
    m::launcher_repack_done(gb(done), gb(total))
}

pub(super) fn repack_time_left(minutes: u64) -> String {
    m::launcher_repack_time_left(minutes)
}

/// Before the time left is known. room: 32
pub(super) fn repack_time_soon() -> &'static str {
    t::LAUNCHER_REPACK_TIME_SOON.get()
}

/// The answer to [`why_button`] here: what is done, then how it goes on.
pub(super) fn repack_why() -> [&'static str; 2] {
    [t::LAUNCHER_REPACK_WHY_WORK.get(), t::LAUNCHER_REPACK_WHY_ONCE.get()]
}

pub(super) fn repack_keeps() -> &'static str {
    t::LAUNCHER_REPACK_KEEPS.get()
}

pub(super) fn repack_offer(minutes: u64) -> String {
    m::launcher_repack_offer(minutes)
}

/// room: 18
pub(super) fn repack_button() -> &'static str {
    t::LAUNCHER_REPACK_BUTTON.get()
}

/// Whole GB, as below.
pub(super) fn repack_confirm(needed: u64, grows: u64) -> String {
    m::launcher_repack_confirm(needed, grows)
}

/// room: 18
pub(super) fn repack_start() -> &'static str {
    t::LAUNCHER_REPACK_START.get()
}

pub(super) fn repack_short(needed: u64, free: u64) -> String {
    m::launcher_repack_short(needed, free)
}

pub(super) fn repack_finished() -> &'static str {
    t::LAUNCHER_REPACK_FINISHED.get()
}

pub(super) fn repack_stopped() -> &'static str {
    t::LAUNCHER_REPACK_STOPPED.get()
}

/// Under the row "Low video memory": its value and `memory`, the bytes the graphics card
/// has of its own (`None`: not told). A value the first start does not give
/// such a card says what it gives.
pub(super) fn low_memory_card(settings: &Settings, memory: Option<u64>) -> String {
    let Some(own) = memory else { return t::LAUNCHER_LOW_MEMORY_UNKNOWN.get().to_owned() };
    let size = ((own + (1 << 29)) >> 30).max(1);
    // Whether it is built into the processor only a device can say: the start asks.
    let small = Card { own, shared: false }.starts_on();
    match (settings.low_video_memory, small) {
        _ if settings.undecided.has(Field::LowVideoMemory) => m::launcher_low_memory_open(size),
        (true, true) => m::launcher_low_memory_on(size),
        (false, false) => m::launcher_low_memory_off(size),
        (true, false) => m::launcher_low_memory_large(size),
        (false, true) => m::launcher_low_memory_small(size),
    }
}
