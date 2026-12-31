//! The line of a game's log that says why it ended, for the launcher's
//! window. A stop's own line first, then a panic, then a refused start; the
//! report lines around them (`STRICT STOP book`, backtraces) and errors that
//! were only logged do not count unless there is nothing else.

use enginehook_adapter::dstorage::piece_store::convert::DAMAGED;
use enginehook_adapter::dstorage::rest::gone::NEEDED_LINE;
use enginehook_adapter::dstorage::settle::{MISSING, ORIGINALS_DAMAGED};
use enginehook_cache::{CACHE_IDENTITY_LOST, CACHE_IDENTITY_UNREAD, CACHE_IN_USE, CACHE_IO};
use crate::code_mods::{CRASHED, HUNG, OVER_HOOK};
use enginehook_d3d12::device::{INTEL_NOT_SUPPORTED, NOT_SUPPORTED, OTHER_CARD};
use enginehook_d3d12::upscale::model::CARD_UNSUPPORTED;

/// The last such line, without its time, number and tag. A conversion without
/// room for its files, or with a damaged or missing file of the game, says so in
/// plain words just before it stops.
pub(super) fn last_error(log: &str) -> Option<String> {
    if let Some(at) = [crate::convert::NO_ROOM, DAMAGED, MISSING, NEEDED_LINE].iter().find_map(|plain| log.rfind(plain)) {
        return log[at..].lines().next().map(|l| l.trim_end().to_owned());
    }
    let ends: [fn(&str) -> bool; 5] = [
        |l| l.contains("STRICT STOP seam="),
        |l| l.contains("enginehook PANIC thread="),
        |l| l.starts_with("Error preparing to play:") || l.contains(" Error: ") || l.starts_with("Error: "),
        |l| l.contains(" [crash] "),
        |l| l.contains(" ERROR "),
    ];
    // A crash report starts with what happened; its last lines are a stack.
    let first = |is: fn(&str) -> bool| log.lines().find(|l| is(l));
    let last = |is: fn(&str) -> bool| log.lines().rev().find(|l| is(l));
    let line = ends.iter().enumerate().find_map(|(i, is)| if i == 3 { first(*is) } else { last(*is) })?;
    Some(without_stamp(line).to_owned())
}

/// `   23.134 #000157 [stop] text` is `text`.
fn without_stamp(line: &str) -> &str {
    let line = line.trim();
    let rest = match line.split_once(" #") {
        Some((time, rest)) if time.trim().parse::<f64>().is_ok() => rest.split_once(' ').map_or(rest, |(_, text)| text.trim_start()),
        _ => line,
    };
    ["[stop] ", "[crash] "].iter().find_map(|tag| rest.strip_prefix(tag)).unwrap_or(rest).trim()
}

const NO_RAY_TRACING: &str = "The graphics card or its driver does not do ray tracing, which the game needs. Update the driver; a card without ray tracing cannot run it.";

const AMD_DRIVER: &str = "AMD's graphics driver did not start for the game. Install the newest AMD driver, or install the one you have again; its version is in the log.";

/// The stops that a PC's setup or its disk causes, by their refusal name, with
/// what to do in plain words. Every other stop is ours to fix and stays as its
/// line.
const SETUP: [(&str, &str); 25] = [
    ("gpu-upload-required", "Resizable BAR is off or missing: turn it on in the PC's firmware (with \"Above 4G decoding\") and update the graphics driver. Before Windows 11 24H2, also turn on Developer Mode in Windows."),
    (INTEL_NOT_SUPPORTED, "The game would run on an Intel graphics card, and the program does not run on those yet. It needs an AMD or NVIDIA card."),
    (NOT_SUPPORTED, "The program has nothing written for the maker of this graphics card. It needs an AMD or NVIDIA card."),
    (OTHER_CARD, "Windows gave the game another graphics card than at its start. Start it again."),
    ("ags-library-missing", "The file amd_ags_x64.dll is missing beside the program. Unpack the whole package again."),
    ("ags-initialize-failed", AMD_DRIVER),
    ("ags-device-create-failed", AMD_DRIVER),
    // An upscaler tool beside the program can give Windows' answer another maker.
    ("nvidia-lane-count", "The graphics card calls itself an NVIDIA one and does not work like one. With OptiScaler on an AMD or Intel card, write Dxgi=false under [Spoofing] in OptiScaler.ini."),
    ("no-adapter", "No graphics card that can run the game was found. Update the graphics driver."),
    ("feature-level-below", "The graphics card is too old for the game, or its driver is. Update the driver."),
    ("device-binding-tier", "The graphics card is too old for the game, or its driver is. Update the driver."),
    ("raytracing-device", NO_RAY_TRACING),
    ("raytracing-tier", NO_RAY_TRACING),
    ("xdxr-raytracing-tier", NO_RAY_TRACING),
    ("budget-below-margin", "The graphics card has too little video memory free for the game. Close the other programs that use it."),
    (CARD_UNSUPPORTED.name(), "This graphics card does not run FSR 4. In Settings, under Display, set Upscaler to Rockstar, the game's own, then start again."),
    // Both files DirectStorage reads are converted ones. A store that is there
    // whole is not looked into again: preparing again repairs nothing, without
    // its folder it is converted anew. The stop's line names the file.
    ("storage-request-failed", "A converted game file could not be read or unpacked. Check the disk of the game data folder. If it is fine, delete the folder of the file the log names: the next start converts it again."),
    (CACHE_IDENTITY_LOST.name(), "The converted game files were changed while the game was starting. Nothing was deleted. Try again: the program puts it right by itself."),
    (CACHE_IDENTITY_UNREAD.name(), "The converted game files are in use by another program, or the disk has a fault. Nothing was changed. Try again; if it does not go away, restart the PC and check the disk."),
    (CACHE_IN_USE.name(), "Another start of the program still works on the converted game files. Wait until it has ended, then try again."),
    (CACHE_IO.name(), "The converted game files could not be read or written: another program uses them, or the disk has a fault. What is done is kept. Try again; if it does not go away, check the disk."),
    (ORIGINALS_DAMAGED.name(), "The game's files are damaged: nothing in them unpacks. Copy the game again from where you have it, or choose the folder of another copy. The converted files were not changed."),
    (HUNG.name(), "A mod with its own code did not finish its start; the line below names it. Switch it off on the Mods page."),
    (CRASHED.name(), "A mod with its own code crashed at its start; the line below names it. Switch it off on the Mods page."),
    (OVER_HOOK.name(), "A mod with its own code changed a part of the game that EngineHook uses itself. The two cannot run together: switch the mod off on the Mods page."),
];

/// What the log says of each mod with its own code that was loaded, after its name.
const FOREIGN: &str = "\" is loaded: code that is not EngineHook's runs in this game";
const WITH: &str = " [mods with their own code: ";

/// `line` with the names of the mods whose code ran in the game of `log`:
/// what went wrong may be theirs.
pub(super) fn with_code_mods(line: String, log: &str) -> String {
    let names: Vec<&str> = log.lines().filter_map(|l| l.split_once(FOREIGN)?.0.rsplit_once('"').map(|(_, name)| name)).collect();
    if names.is_empty() { line } else { format!("{line}{WITH}{}]", names.join(", ")) }
}

/// The same line without those names, and the sentence they are worth.
pub(super) fn code_mods_of(line: &str) -> (&str, Option<String>) {
    match line.strip_suffix(']').and_then(|l| l.rsplit_once(WITH)) {
        Some((line, names)) => (line, Some(format!("Mods with their own code were running: {names}. The cause can be one of them: try again with them switched off."))),
        None => (line, None),
    }
}

/// The stops after which the same start may go well.
const AGAIN: [&str; 4] = [CACHE_IDENTITY_LOST.name(), CACHE_IDENTITY_UNREAD.name(), CACHE_IN_USE.name(), CACHE_IO.name()];

/// What the player can do at once about the stop `line` names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    TryAgain,
    ChooseGame,
}

pub(super) fn way_on(line: &str) -> Option<Way> {
    if line.starts_with(MISSING) || names(line).any(|name| name == ORIGINALS_DAMAGED.name()) {
        return Some(Way::ChooseGame);
    }
    names(line).any(|name| AGAIN.contains(&name)).then_some(Way::TryAgain)
}

/// The refusals a line of a stop names: its own, that of a cause in it, and the one
/// the preparation alone ended with (`crate::prewarm`: `Error: prewarm: pieces: name`).
fn names(line: &str) -> impl Iterator<Item = &str> {
    const PREWARM: [&str; 2] = ["Error: prewarm: pieces: ", "Error: prewarm: textures: "];
    let stop = line.strip_prefix("STRICT STOP seam=");
    let refusals = stop.into_iter().flat_map(|stop| stop.split(" refusal=").skip(1));
    let prewarm = PREWARM.into_iter().filter(move |_| stop.is_some() || line.starts_with(PREWARM[0]) || line.starts_with(PREWARM[1]));
    let ended = prewarm.flat_map(move |said| line.split(said).skip(1));
    refusals.chain(ended).filter_map(|rest| rest.split([' ', '"']).next())
}

/// What to do about the stop `line` names, when the PC's setup causes it. The
/// stop of a preparation that ended in its own process holds that process's
/// stop as its cause: both names count.
pub(super) fn setup_words(line: &str) -> Option<&'static str> {
    names(line).find_map(words_of)
}

/// The same for the stop's name alone.
pub(super) fn words_of(name: &str) -> Option<&'static str> {
    SETUP.iter().find(|(stop, _)| *stop == name).map(|(_, words)| *words)
}

/// A process's end code as people look it up: small ones as numbers, a
/// Windows status in hexadecimal.
pub(super) fn code_text(code: Option<i32>) -> String {
    match code {
        Some(code) if code < 0 => format!("0x{:08X}", code as u32),
        Some(code) => code.to_string(),
        None => "unknown".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::{code_mods_of, code_text, last_error, setup_words, with_code_mods};

    const STOP: &str = "    1.000 #000001  WARN [boot] enginehook: slow\n   12.890 #000099 ERROR [boot] enginehook_d3d12: logged, not stopped\n   23.020 #000100 [stop] STRICT STOP seam=watchdog refusal=no-progress s=20 at=crates/a.rs:7\n   23.020 #000101 [stop] STRICT STOP start flavour=standard\n   23.020 #000149 [stop] STRICT STOP book summary: 0 live\n   23.134 #000157 [stop] STRICT STOP backtrace thread=enginehook-watchdog at=crates/a.rs:7\n   23.134 #000190 [stop] STRICT STOP stores shaders=done assets-list=done\n";

    #[test]
    fn a_stop_is_its_own_line_not_its_report() {
        assert_eq!(last_error(STOP).unwrap(), "STRICT STOP seam=watchdog refusal=no-progress s=20 at=crates/a.rs:7");
        let two = format!("{STOP}   24.000 #000191 [stop] STRICT STOP seam=second refusal=later\n");
        assert_eq!(last_error(&two).unwrap(), "STRICT STOP seam=second refusal=later");
    }

    #[test]
    fn a_panic_a_refused_start_and_a_crash_are_found() {
        let panic = "    2.0 #000003 [crash] enginehook PANIC thread=main at=a.rs:1 payload=boom\n    2.0 #000004 [crash]   0: frame\n";
        assert_eq!(last_error(panic).unwrap(), "enginehook PANIC thread=main at=a.rs:1 payload=boom");
        let start = "# version=2.0.0\nError preparing to play: no game_scarlett_master.exe in the game folder\n";
        assert_eq!(last_error(start).unwrap(), "Error preparing to play: no game_scarlett_master.exe in the game folder");
        let run = "    0.900 #000004  INFO [boot] a: b\n    1.000 #000005 Error: 2 of the game's archives are not there\n";
        assert_eq!(last_error(run).unwrap(), "Error: 2 of the game's archives are not there");
        let crash = "    2.0 #000003 [crash] exception 0xC0000005 at title+0x10\n    2.0 #000004 [crash]   #1 title+0x20\n";
        assert_eq!(last_error(crash).unwrap(), "exception 0xC0000005 at title+0x10");
    }

    #[test]
    fn a_logged_error_is_the_last_resort_and_a_clean_log_has_none() {
        assert_eq!(last_error("   12.890 #000099 ERROR [boot] enginehook_d3d12: lost\n").unwrap(), "ERROR [boot] enginehook_d3d12: lost");
        assert_eq!(last_error("    1.000 #000001  INFO [boot] a: fine\n"), None);
        assert_eq!(last_error(""), None);
        let full = format!("    9.000 #000050  INFO [boot] enginehook: preparation: pieces         {} it has 3.0 GB free.\n{STOP}", crate::convert::NO_ROOM);
        assert_eq!(last_error(&full).unwrap(), "Not enough disk space: it has 3.0 GB free.");
        let broken = format!("    1.600 #000014 ERROR [io] enginehook_adapter::dstorage: {} a.rpf. Copy it again.\n    1.609 #000015 Error: prewarm: pieces: dstorage-inflate-failed\n", super::DAMAGED);
        assert_eq!(last_error(&broken).unwrap(), "A file of the game is damaged: a.rpf. Copy it again.");
    }

    #[test]
    fn a_stop_of_the_pcs_setup_says_what_to_do() {
        let words = setup_words("STRICT STOP seam=device refusal=gpu-upload-required at=crates/a.rs:7").unwrap();
        assert!(words.starts_with("Resizable BAR is off"));
        assert!(setup_words("STRICT STOP seam=device refusal=ags-device-create-failed").unwrap().contains("newest AMD driver"));
        assert!(setup_words("STRICT STOP seam=device refusal=nvidia-lane-count").unwrap().contains("Dxgi=false"));
        assert!(setup_words("STRICT STOP seam=device refusal=intel-not-supported").unwrap().contains("AMD or NVIDIA"));
        let model = "STRICT STOP seam=upscale/fsr4 refusal=fsr4-card-unsupported model=auto help=\"this graphics card does not run FSR 4\" at=crates/a.rs:7";
        for line in [model.to_owned(), format!("STRICT STOP seam=prepare/child refusal=prepare-child-failed cause=\"{model}\" at=crates/a.rs:9")] {
            let words = setup_words(&line).unwrap();
            assert!(words.contains("does not run FSR 4") && words.contains("set Upscaler to Rockstar"), "{words}");
        }
        assert_eq!(setup_words("STRICT STOP seam=watchdog refusal=no-progress s=20 at=crates/a.rs:7"), None, "ours to fix");
        assert_eq!(setup_words("STRICT STOP seam=a refusal=raytracing-tier-of-ours"), None, "the whole name");
        assert_eq!(setup_words("Error: refusal=gpu-upload-required"), None, "only a stop's own line");
        let child = "STRICT STOP seam=prepare/child refusal=prepare-child-failed cause=\"STRICT STOP seam=create/device refusal=gpu-upload-required at=crates/a.rs:7\" at=crates/a.rs:9";
        assert!(setup_words(child).unwrap().starts_with("Resizable BAR is off"), "the preparation's own stop");
    }

    #[test]
    fn a_stop_of_the_converted_files_offers_what_the_player_can_do() {
        use super::{MISSING, Way, way_on};
        for name in super::AGAIN {
            for line in [
                format!("STRICT STOP seam=content/stored-gpu refusal={name} at=crates/a.rs:7"),
                format!("Error: prewarm: pieces: {name}"),
                format!("STRICT STOP seam=prepare/child refusal=prepare-child-failed cause=\"Error: prewarm: textures: {name}\" at=crates/a.rs:9"),
            ] {
                assert_eq!(way_on(&line), Some(Way::TryAgain), "{line}");
                let words = setup_words(&line).unwrap();
                assert!(!words.contains("cache.toml") && words.to_lowercase().contains("try again"), "{words}");
            }
        }
        assert_eq!(way_on("Error: prewarm: pieces: stored-originals-damaged"), Some(Way::ChooseGame));
        assert_eq!(way_on(&format!("{MISSING} levels.rpf.")), Some(Way::ChooseGame));
        for other in ["STRICT STOP seam=a refusal=b", "Error: the game ended", "the log says cache-io", "Error: prewarm: shaders: cache-io"] {
            assert_eq!(way_on(other), None, "{other}");
        }
        let log = format!("    1.6 #000014 ERROR [io] enginehook_adapter::dstorage: {MISSING} levels.rpf. Put them back.\n    1.7 #000015 Error: prewarm: pieces: stored-originals-missing\n");
        assert_eq!(last_error(&log).unwrap(), format!("{MISSING} levels.rpf. Put them back."));
    }

    #[test]
    fn a_converted_file_that_cannot_be_read_says_disk_first_and_what_repairs_it() {
        let name = enginehook_d3d12::storage::REQUEST_FAILED.name();
        let line = format!(r"STRICT STOP seam=d3d12/storage refusal={name} queue=buffers hresult=0x89240008 value=7 batch_loads=1 file=D:\cache\enginehook\pieces\store.data offset=0x0 at=crates/a.rs:7");
        let words = setup_words(&line).unwrap();
        assert!(words.contains("Check the disk") && words.contains("delete the folder"), "{words}");
    }

    #[test]
    fn end_codes_read_as_people_search_them() {
        assert_eq!(code_text(Some(1)), "1");
        assert_eq!(code_text(Some(0xC000_0409_u32 as i32)), "0xC0000409");
        assert_eq!(code_text(None), "unknown");
    }

    #[test]
    fn a_failure_names_the_mods_whose_code_ran() {
        let load = |name: &str| format!("    1.0 #000001  WARN [boot] enginehook: mods: \"{name}\" is loaded: code that is not EngineHook's runs in this game\n");
        let log = format!("{}{}{STOP}", load("a.asi"), load("b.dll"));
        let line = with_code_mods(last_error(&log).unwrap(), &log);
        let (plain, words) = code_mods_of(&line);
        assert_eq!(plain, last_error(STOP).unwrap());
        assert!(words.unwrap().contains("running: a.asi, b.dll."));
        assert_eq!(with_code_mods("x".into(), STOP), "x", "none ran");
        assert_eq!(code_mods_of("x [y]"), ("x [y]", None));
        assert!(setup_words("STRICT STOP seam=mods/code refusal=code-mod-start-hung mod=\"a.asi\"").unwrap().contains("Mods page"));
    }
}
