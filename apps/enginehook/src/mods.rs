//! The mods folder at the start of the game, and the author's check of one
//! mod. The folder's rules are `enginehook-mods`; the guide is
//! `docs/modding.md`. Nothing here touches the game's folder.

use std::path::Path;

use anyhow::Result;
use enginehook_mods::manifest::Target;
use enginehook_mods::Layer;

/// `enginehook --check-mod <path>` is the command `check-mod <path>`.
pub(crate) const CHECK_OPTION: &str = "--check-mod";
pub(crate) const CHECK_COMMAND: &str = "check-mod";

/// The kinds of file this program replaces in the running title. A layer is
/// named here when its seam is installed; the
/// files of the others are read, checked and named as not used yet.
pub(crate) const SERVED: &[Layer] = &[Layer::Data];

/// The seams of [`SERVED`], as the report names them.
#[cfg(windows)]
const SEAMS: &[&str] = &[enginehook_adapter::mod_files::SEAM];

/// The mods folder of a start that has mods in use: its mark is taken away
/// when the title ends in order ([`at_end`]).
#[cfg(windows)]
static IN_USE: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// The mods folder as a start of the game reads it, and the data files that
/// the title can be handed.
#[cfg(windows)]
pub(crate) fn read(dir: &Path, no_mods: bool) -> (enginehook_mods::Scan, data::Good) {
    let mut scan = enginehook_mods::scan(dir, &Target::this_program(), &enginehook_mods::Mode { unpack: true, no_mods, served: SERVED });
    let good = data::look(dir, &mut scan);
    (scan, good)
}

/// Reads the player's mods before the title starts: the log names every mod
/// in use and every one left out, with the reason; the same goes into the
/// folder's own report. The data files of the mods in use are handed to their
/// seam, and the files with code that the player allowed are kept for
/// [`crate::code_mods::load`]. No mods folder: nothing is read, written or installed.
#[cfg(windows)]
pub(crate) fn at_start(data_dir: &Path, no_mods: bool) {
    use enginehook_mods::{held, report};
    let dir = data_dir.join(enginehook_mods::DIR);
    if !dir.is_dir() {
        return;
    }
    if let Err(e) = held::settle(&dir) {
        tracing::warn!("mods: the folder's own notes could not be written ({e}); mods stay off for this start");
        return;
    }
    let target = Target::this_program();
    let (mut scan, good) = read(&dir, no_mods);
    let installed = !scan.index.data.is_empty() && data::hand_over(&dir, &mut scan, good);
    for line in report::log_lines(&scan) {
        tracing::info!("{line}");
    }
    for sentence in scan.sentences() {
        tracing::warn!("mods: {sentence}");
    }
    if !scan.mods.is_empty()
        && let Err(e) = report::write(&dir, &scan, &target, if installed { SEAMS } else { &[] })
    {
        tracing::warn!("mods: the report could not be written ({e})");
    }
    let code = crate::code_mods::at_start(data_dir, no_mods || scan.held);
    if installed || !code.is_empty() {
        let used = scan.active().map(|m| m.manifest.id.clone()).filter(|_| installed);
        let ids: Vec<String> = used.chain(code).collect();
        match held::starting(&dir, &ids) {
            Ok(()) => drop(IN_USE.set(dir)),
            Err(e) => {
                // Without the mark a crash would not hold them off next time.
                crate::code_mods::forget();
                tracing::warn!("mods: the mark of this start could not be written ({e}); mods with their own code are not loaded");
            }
        }
    }
}

/// The title ended in order (it returned, or the player closed it): the start
/// with mods was a good one. A start that stops on the way never comes here,
/// and the next one holds the mods off.
#[cfg(windows)]
pub(crate) fn at_end() {
    if let Some(dir) = IN_USE.get()
        && let Err(e) = enginehook_mods::held::ended_in_order(dir)
    {
        tracing::warn!("mods: the mark of this start could not be taken away ({e})");
    }
}

/// What the next start of the game will make of the mods folder: the game's own
/// reading, and its look at each data file, without a write. A zip that is not
/// unpacked yet is known by its list of files. `running`: a game uses the
/// folder now.
#[cfg(windows)]
pub(crate) fn preview(data_dir: &Path, running: bool) -> enginehook_mods::Scan {
    let dir = data_dir.join(enginehook_mods::DIR);
    let mut scan = enginehook_mods::preview(&dir, &Target::this_program(), SERVED, running);
    data::look(&dir, &mut scan);
    scan
}

/// The author's check: every line to the console, and a failing exit code
/// when the mod would not be used as it is.
pub(crate) fn check(path: &Path) -> Result<()> {
    let checked = enginehook_mods::check::check(path, &Target::this_program());
    for line in &checked.lines {
        println!("{line}");
    }
    anyhow::ensure!(checked.good, "the mod would not be used as it is");
    Ok(())
}

#[cfg(all(test, windows))]
mod tests;

/// The data files of the mods in use, as their seam takes them.
#[cfg(windows)]
mod data {
    use std::collections::{BTreeMap, HashMap};
    use std::io::Read;
    use std::os::windows::fs::MetadataExt;
    use std::path::Path;

    use enginehook_adapter::mod_files::{File, Folder, MAX_PATH, Mount};
    use enginehook_mods::texts::{self, Said};
    use enginehook_mods::{Layer, Scan, layout};

    /// The files the title can be handed, by their mod and their key: the
    /// folder on the mods drive, without the letter, and the file in it.
    pub(super) type Good = HashMap<(usize, String), (String, File)>;

    /// The bytes of a drive's `m:`.
    const LETTER: usize = 2;

    /// `path` under the mods folder as the title names it on the mods drive,
    /// without its last parts `tail` (the file's name under the mount): the
    /// folder of the mod's files for one mount.
    fn folder_of(mods_dir: &Path, path: &Path, tail: &[&str]) -> Option<String> {
        let parts: Vec<&str> = path.strip_prefix(mods_dir).ok()?.iter().map(|p| p.to_str()).collect::<Option<_>>()?;
        let kept = parts.len().checked_sub(tail.len()).filter(|&kept| kept > 0)?;
        // The title opens the folder's path followed by its own name for the
        // file: a file kept under another name could not be opened.
        if !parts[kept..].iter().zip(tail).all(|(part, name)| part.eq_ignore_ascii_case(name)) {
            return None;
        }
        Some(format!("/{}", parts[..kept].join("/")))
    }

    /// `on_disk`: whether the file is there to be looked into.
    fn take(mods_dir: &Path, shown: &str, key: &str, path: &Path, on_disk: bool) -> Result<(String, File), Said> {
        let named = || Said::new(texts::DATA_NOT_READ).with("mod", shown).with("file", format!("data/{key}"));
        let Some((_, rest)) = key.split_once('/') else { return Err(named().with("what", "it lies beside the mount folders, not in one")) };
        let Some(folder) = folder_of(mods_dir, path, &rest.split('/').collect::<Vec<_>>()) else {
            return Err(named().with("what", "in the mod it has another name than the one the game opens"));
        };
        if LETTER + folder.len() + 1 + rest.len() > MAX_PATH {
            return Err(Said::new(texts::DATA_PATH_LONG).with("mod", shown).with("file", format!("data/{key}")));
        }
        if !on_disk {
            return Ok((folder, File { key: rest.to_owned(), attributes: 0 }));
        }
        let mut head = [0u8; 4];
        let read = std::fs::File::open(path).and_then(|mut f| {
            let attributes = f.metadata()?.file_attributes();
            let got = f.read(&mut head)?;
            Ok((attributes, got))
        });
        let (attributes, got) = read.map_err(|e| named().with("what", e.to_string()))?;
        match layout::packed(&head[..got]) {
            Some(kind) => Err(Said::new(texts::FILE_PACKED).with("mod", shown).with("file", format!("data/{key}")).with("kind", kind)),
            None => Ok((folder, File { key: rest.to_owned(), attributes })),
        }
    }

    /// Looks at every data file of the mods in use. One that the title could
    /// not be handed is named with its mod and set aside; a mod without any
    /// other is not in use.
    pub(super) fn look(mods_dir: &Path, scan: &mut Scan) -> Good {
        let mut good = Good::new();
        scan.set_aside(super::SERVED, |at, m, file| {
            if file.layer != Layer::Data {
                return None;
            }
            let path = file.rel.split('/').fold(m.root.clone(), |p, part| p.join(part));
            // Before a start the files of a new zip are not on the disk yet.
            match take(mods_dir, &m.shown(), &file.key, &path, !m.unpack_pending) {
                Ok(taken) => {
                    good.insert((at, file.key.clone()), taken);
                    None
                }
                Err(said) => Some(said),
            }
        });
        good
    }

    /// The files by mount name, then by the mod's place in the player's order
    /// and its folder.
    type Mounts = BTreeMap<String, BTreeMap<(usize, String), Vec<File>>>;

    /// The files of the table, for the mods folder on `drive`.
    fn sort(drive: char, scan: &Scan, mut good: Good) -> Mounts {
        let mut mounts = Mounts::new();
        let mut keys: Vec<&String> = scan.index.data.keys().collect();
        keys.sort();
        for key in keys {
            let owner = scan.index.data[key].owner;
            let Some(rank) = scan.order.iter().position(|&i| i == owner) else { continue };
            let Some((folder, file)) = good.remove(&(owner, key.clone())) else { continue };
            let mount = key.split('/').next().unwrap_or_default().to_owned();
            mounts.entry(mount).or_default().entry((rank, format!("{}:{folder}", drive.to_ascii_lowercase()))).or_default().push(file);
        }
        mounts
    }

    /// Builds the seam's plan from the table of data files and gives it over.
    /// Whether the seam has a plan.
    pub(super) fn hand_over(mods_dir: &Path, scan: &mut Scan, good: Good) -> bool {
        let refuse = |scan: &mut Scan, what: String| {
            scan.notes.push(Said::new(texts::NO_DRIVE).with("what", what));
            false
        };
        // The title's own drives are pinned after this (`run`): never theirs.
        let Some(drive) = enginehook_hle::modules::files::mount(mods_dir).filter(|d| !matches!(d, 'G' | 'T')) else {
            return refuse(scan, "no drive letter is free for the mods folder".to_owned());
        };
        let plan: Vec<Mount> = sort(drive, scan, good)
            .into_iter()
            .map(|(mount, folders)| Mount {
                prefix: format!("{mount}:/"),
                folders: folders.into_iter().map(|((rank, folder), files)| Folder { owner: scan.mods[scan.order[rank]].manifest.id.clone(), folder, files }).collect(),
            })
            .collect();
        if plan.is_empty() {
            return false;
        }
        match enginehook_adapter::mod_files::plan(plan) {
            Ok(()) => true,
            Err(refusal) => refuse(scan, format!("their list was refused ({})", refusal.name())),
        }
    }
}
