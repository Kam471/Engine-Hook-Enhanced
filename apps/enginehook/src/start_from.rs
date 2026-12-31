//! A build beside another one starts with what that one has: `start-from.txt`
//! beside the program names the other program's folder.
//!
//! Once, before anything else is made in this program's data folder, it takes
//! over the settings, the keys, the saves and the converted game files. The
//! other folder is only read. The two large data files of the converted files
//! are not copied: they get a second name here (a hard link), which takes no
//! room. Play only reads them, and whoever would write into one gets a copy
//! first (`enginehook_cache`, `store::shared`).
//!
//! The other program may be of a version that had the game data in `data/cache/`.
//! What it has comes here in the places it has there, and [`crate::moved`], which
//! runs after this, gives everything its present one.
//!
//! Each part is made under a name of its own and gets the right one when it is
//! whole, and [`MARK`] says that all is done: a start that was interrupted goes
//! on at the next one. What is here already is never replaced.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use enginehook_host::{Config, layout};

/// Beside the program: the folder of the program to start from.
const FILE: &str = "start-from.txt";
/// In the data folder: it was done, and from where.
const MARK: &str = "started-from.txt";
/// In that file: the pipelines were asked for ([`asks`]).
const ASKED: &str = "pipelines asked for";
/// AMD's file is too large for some ways to bring a build to a PC.
const UPSCALER: &str = "amd_fidelityfx_upscaler_dx12.dll";
/// What a session that writes the converted files has beside them.
const UNFINISHED: [&str; 2] = ["store.writing", "store.checkpoint"];

/// The folder that `text` names, from the program's folder `base`.
fn named(text: &str, base: &Path) -> Option<PathBuf> {
    let line = text.trim_start_matches('\u{feff}').lines().map(str::trim).find(|line| !line.is_empty() && !line.starts_with('#'))?;
    Some(base.join(line.trim_matches('"')))
}

/// Takes over what the other folder has, if this program has such a file and
/// has not done it yet. An error says what is in the way: the program should
/// then not go on and prepare everything anew.
pub(crate) fn once() -> Result<()> {
    let Ok(config) = Config::load() else { return Ok(()) };
    let Some(theirs) = fs::read_to_string(config.program_dir.join(FILE)).ok().and_then(|text| named(&text, &config.program_dir)) else {
        return Ok(());
    };
    if let Ok(done) = fs::read_to_string(config.data_dir.join(MARK)) {
        // The first version of this did not ask for the pipelines.
        if !done.contains(ASKED) {
            let _here = crate::play::hold(&config.data_dir)?;
            asks(&config.game_data_dir)?;
            fs::write(config.data_dir.join(MARK), format!("{done}{ASKED}\n"))?;
        }
        return Ok(());
    }
    let from = theirs.join(layout::DATA);
    if !from.is_dir() {
        // It may be gone for good: this one then prepares its own.
        println!("start-from     nothing there: {}", from.display());
        return Ok(());
    }
    enginehook_host::data_folder::check_place(&config)?;
    let apart = fs::canonicalize(&from).ok() != fs::canonicalize(&config.data_dir).ok();
    ensure!(apart, "{FILE} names this program's own folder ({})", theirs.display());
    let _here = crate::play::hold(&config.data_dir)?;
    let _there = crate::play::hold(&from).with_context(|| format!("This version takes over the prepared files and saves of the one in {}. Close that one first, then start this one again", theirs.display()))?;
    takes(&theirs, &config.program_dir, &config.data_dir, &config.game_data_dir)
        .with_context(|| format!("The prepared files and saves in {} could not be taken over. Nothing there was changed. To let this version prepare its own files (about 190 GB), delete {FILE} beside enginehook.exe", theirs.display()))
}

fn takes(theirs: &Path, program: &Path, data: &Path, game_data: &Path) -> Result<()> {
    let from = theirs.join(layout::DATA);
    fs::create_dir_all(data.join(layout::SETTINGS))?;
    fs::create_dir_all(game_data)?;
    file(&theirs.join(UPSCALER), &program.join(UPSCALER))?;
    for name in [enginehook_settings::file::FILE_NAME, layout::KEYS, layout::LAUNCHER_SETTINGS] {
        // Beside `saves`: where an earlier version had them, here too.
        if data.join(name).exists() {
            continue;
        }
        let now = from.join(layout::SETTINGS).join(name);
        let there = if now.is_file() { now } else { from.join(name) };
        file(&there, &data.join(layout::SETTINGS).join(name))?;
    }
    folder(&from.join(layout::SAVES), &data.join(layout::SAVES), &fs_copy)?;
    let old = earlier(&from);
    if !game_data.join(layout::ASSETS).exists() && !earlier(game_data).is_dir() {
        if old.is_dir() {
            fs::create_dir_all(game_data.join(layout::OLD_CACHE))?;
            folder(&old, &earlier(game_data), &converted)?;
        } else {
            // The small part first: with `assets` here all of it is.
            folder(&layout::compiled(&from), &layout::compiled(game_data), &converted)?;
            folder(&from.join(layout::ASSETS), &game_data.join(layout::ASSETS), &converted)?;
        }
    }
    asks(game_data)?;
    fs::write(data.join(MARK), format!("{}\n{ASKED}\n", theirs.display()))?;
    Ok(())
}

/// Where versions before the present folders had the converted files.
fn earlier(game_data: &Path) -> PathBuf {
    game_data.join(layout::OLD_CACHE).join(layout::OLD_CONVERTED)
}

/// Has the listed pipelines prepared for this program before its first game:
/// the driver may have compiled them for the other one alone, and then each
/// would be compiled in play, where it is seen.
fn asks(game_data: &Path) -> Result<()> {
    for pipelines in [layout::compiled(game_data).join(layout::PIPELINES), earlier(game_data).join(layout::PIPELINES)] {
        if pipelines.is_dir() {
            fs::write(pipelines.join(enginehook_d3d12::pipeline::TAKEN_OVER), "")?;
        }
    }
    Ok(())
}

/// `name` with something after it: what is not whole yet.
fn part(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_owned();
    name.push(".part");
    path.with_file_name(name)
}

fn fs_copy(from: &Path, to: &Path) -> Result<()> {
    fs::copy(from, to).map(drop).with_context(|| format!("copying {}", from.display()))
}

/// Copies one file, if it is there and this program has none.
fn file(from: &Path, to: &Path) -> Result<()> {
    if !from.is_file() || to.exists() {
        return Ok(());
    }
    let part = part(to);
    fs_copy(from, &part)?;
    right_name(&part, to)
}

/// Gives what is whole its right name. Windows refuses that while a virus
/// scanner looks at a file just written: it is asked again for a while.
fn right_name(part: &Path, to: &Path) -> Result<()> {
    let mut tries = 0;
    loop {
        match fs::rename(part, to) {
            Err(error) if tries < 40 && error.kind() == std::io::ErrorKind::PermissionDenied => tries += 1,
            named => return named.with_context(|| format!("naming {}", to.display())),
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

/// Takes over a folder with all in it, each file by `one`, if it is there and
/// this program has none.
fn folder(from: &Path, to: &Path, one: &dyn Fn(&Path, &Path) -> Result<()>) -> Result<()> {
    if !from.is_dir() || to.exists() {
        return Ok(());
    }
    let part = part(to);
    if part.exists() {
        // Of an interrupted start of ours. A second name goes, the file stays.
        fs::remove_dir_all(&part).with_context(|| format!("removing {}", part.display()))?;
    }
    all(from, &part, one)?;
    right_name(&part, to)
}

fn all(from: &Path, to: &Path, one: &dyn Fn(&Path, &Path) -> Result<()>) -> Result<()> {
    fs::create_dir_all(to).with_context(|| format!("making {}", to.display()))?;
    for entry in fs::read_dir(from).with_context(|| format!("reading {}", from.display()))? {
        let entry = entry?;
        let (from, to) = (entry.path(), to.join(entry.file_name()));
        if entry.file_type()?.is_dir() { all(&from, &to, one)? } else { one(&from, &to)? }
    }
    Ok(())
}

/// One file of the converted ones: a data file by a second name, the locks not
/// at all, everything else as a copy.
fn converted(from: &Path, to: &Path) -> Result<()> {
    let name = from.file_name().and_then(|name| name.to_str()).unwrap_or_default();
    ensure!(!UNFINISHED.contains(&name), "its preparation has not ended ({name}). Start that version once more, let it finish, close it, and start this one again");
    if name.ends_with(".lock") {
        return Ok(());
    }
    if name.starts_with("store") && name.ends_with(".data") {
        return fs::hard_link(from, to).with_context(|| format!("sharing {} (both versions must be on the same drive)", from.display()));
    }
    fs_copy(from, to)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every file under `dir`, with its text.
    fn found(dir: &Path) -> Vec<(String, String)> {
        let mut found = Vec::new();
        let mut open = vec![dir.to_path_buf()];
        while let Some(folder) = open.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    open.push(path);
                } else {
                    let name = path.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/");
                    found.push((name, fs::read_to_string(path).unwrap()));
                }
            }
        }
        found.sort();
        found
    }

    fn other(at: &Path) {
        for (name, text) in [
            ("amd_fidelityfx_upscaler_dx12.dll", "dll"),
            ("data/enginehook-settings.ini", "settings"),
            ("data/enginehook-keys.ini", "keys"),
            ("data/logs/a.log", "log"),
            ("data/saves/7952987A/saves/x/SARC0001/v1", "save"),
            ("data/cache/images/image.dll", "image"),
            ("data/cache/enginehook/assets.lock", ""),
            ("data/cache/enginehook/assets/store.data", "large"),
            ("data/cache/enginehook/assets/store.manifest", "manifest"),
            ("data/cache/enginehook/p2/blobs/packs/data-000.pak", "pack"),
            ("data/cache/enginehook/pipelines/card.walked", "walked"),
        ] {
            let path = at.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
    }

    #[test]
    fn everything_but_logs_and_locks_is_taken_over_and_the_other_folder_stays() {
        let tmp = tempfile::tempdir().unwrap();
        let (theirs, ours) = (tmp.path().join("one"), tmp.path().join("two"));
        other(&theirs);
        let before = found(&theirs);
        fs::create_dir(&ours).unwrap();
        // What an interrupted start left.
        fs::create_dir_all(ours.join("data/cache/enginehook.part/assets")).unwrap();
        fs::hard_link(theirs.join("data/cache/enginehook/assets/store.data"), ours.join("data/cache/enginehook.part/assets/store.data")).unwrap();
        takes(&theirs, &ours, &ours.join("data"), &ours.join("data")).unwrap();
        let names: Vec<_> = found(&ours).into_iter().map(|(name, _)| name).collect();
        assert_eq!(
            names,
            [
                "amd_fidelityfx_upscaler_dx12.dll",
                "data/cache/enginehook/assets/store.data",
                "data/cache/enginehook/assets/store.manifest",
                "data/cache/enginehook/p2/blobs/packs/data-000.pak",
                "data/cache/enginehook/pipelines/card.walked",
                "data/cache/enginehook/pipelines/taken-over",
                "data/saves/7952987A/saves/x/SARC0001/v1",
                "data/settings/enginehook-keys.ini",
                "data/settings/enginehook-settings.ini",
                "data/started-from.txt",
            ]
        );
        // A copy is ours, and changing it leaves theirs.
        fs::write(ours.join("data/saves/7952987A/saves/x/SARC0001/v1"), "played on").unwrap();
        fs::write(ours.join("data/cache/enginehook/p2/blobs/packs/data-000.pak"), "more").unwrap();
        assert_eq!(found(&theirs), before);
        // And removing this folder does too.
        fs::remove_dir_all(&ours).unwrap();
        assert_eq!(found(&theirs), before);
    }

    #[test]
    fn the_present_folders_are_taken_over_in_their_places() {
        let tmp = tempfile::tempdir().unwrap();
        let (theirs, ours) = (tmp.path().join("one"), tmp.path().join("two"));
        for (name, text) in [
            // What `moved` leaves in the old folder's place.
            ("data/cache/enginehook", "EngineHook's game data is elsewhere"),
            ("data/settings/enginehook-settings.ini", "settings"),
            ("data/saves/enginehook-achievements.txt", "achievements"),
            ("data/assets/textures.lock", ""),
            ("data/assets/textures/store.data", "large"),
            ("data/assets/shaders/p2/blobs/packs/data-000.pak", "pack"),
            ("data/assets/game/image.ttpf", "rest"),
            ("data/compiled/pipelines/card.walked", "walked"),
            ("data/temp/x", "temp"),
        ] {
            let path = theirs.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let before = found(&theirs);
        fs::create_dir(&ours).unwrap();
        takes(&theirs, &ours, &ours.join("data"), &ours.join("data")).unwrap();
        let names: Vec<_> = found(&ours).into_iter().map(|(name, _)| name).collect();
        assert_eq!(
            names,
            [
                "data/assets/game/image.ttpf",
                "data/assets/shaders/p2/blobs/packs/data-000.pak",
                "data/assets/textures/store.data",
                "data/compiled/pipelines/card.walked",
                "data/compiled/pipelines/taken-over",
                "data/saves/enginehook-achievements.txt",
                "data/settings/enginehook-settings.ini",
                "data/started-from.txt",
            ]
        );
        assert_eq!(found(&theirs), before);
    }

    #[test]
    fn what_is_here_already_stays_and_unfinished_files_are_not_taken() {
        let tmp = tempfile::tempdir().unwrap();
        let (theirs, ours) = (tmp.path().join("one"), tmp.path().join("two"));
        other(&theirs);
        fs::create_dir_all(ours.join("data/saves")).unwrap();
        fs::write(ours.join("data/enginehook-settings.ini"), "mine").unwrap();
        fs::write(theirs.join("data/cache/enginehook/assets/store.writing"), "").unwrap();
        let refused = takes(&theirs, &ours, &ours.join("data"), &ours.join("data")).unwrap_err();
        assert!(format!("{refused:#}").contains("has not ended"), "{refused:#}");
        assert!(!ours.join("data/cache/enginehook").exists() && !ours.join("data/settings/enginehook-settings.ini").exists() && !ours.join("data").join(MARK).exists());
        assert_eq!(fs::read_to_string(ours.join("data/enginehook-settings.ini")).unwrap(), "mine");
        assert_eq!(fs::read_dir(ours.join("data/saves")).unwrap().count(), 0);
        // It ended: the next start goes on.
        fs::remove_file(theirs.join("data/cache/enginehook/assets/store.writing")).unwrap();
        takes(&theirs, &ours, &ours.join("data"), &ours.join("data")).unwrap();
        assert!(ours.join("data/cache/enginehook/assets/store.data").exists() && ours.join("data").join(MARK).exists());
    }

    #[test]
    fn the_file_names_a_folder_from_the_programs_own() {
        let base = Path::new("base");
        assert_eq!(named("\u{feff}# words\r\n\r\n \"..\\one\" \r\n", base), Some(base.join("..\\one")));
        assert_eq!(named("# words only", base), None);
    }
}
