//! The mods folder of the data folder: every mod in it, which are used and in
//! which order, and the table of the files they replace.
//!
//! A mod is a folder or a zip, read in the layouts authors already use
//! ([`layout`]), with the `openrage-mod/1` manifest and load order
//! ([`manifest`], [`order`]). This crate knows no fact of the title and
//! installs nothing: the seams that serve a replaced file take the finished
//! [`Index`]. With no mod in use the index is empty and no seam is installed.
//! The design: `docs/modding.md`.

pub mod check;
pub mod held;
pub mod json;
pub mod layout;
pub mod manifest;
pub mod order;
pub mod report;
pub mod texts;
pub mod zip;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_order;
#[cfg(test)]
mod tests_zip;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub use layout::{FileEntry, Layer, Shape};
pub use manifest::{Manifest, Target};
pub use order::LoadOrder;
pub use texts::Said;

/// The folder of mods inside the data folder.
pub const DIR: &str = "mods";
/// What this program keeps inside the mods folder (unpacked zips, state, report).
pub const OWN_DIR: &str = ".enginehook";
/// A folder with this ending is parked: seen, not used.
pub const PARKED: &str = ".disabled";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Not decided yet (inside [`scan`] only).
    Candidate,
    Active,
    /// Good, but none of its files is of a kind this program replaces yet.
    NotYet,
    /// Switched off by the player or by its own manifest.
    Off,
    Parked,
    /// Off after a game that did not end in order ([`held`]).
    Held,
    /// Off for this one start (`--no-mods`).
    NotThisStart,
    Unreadable,
    OtherTarget,
    NeedsNewerProgram,
    MissingDependency,
    DeclaredConflict,
    DuplicateId,
    /// Only programs or scripts in it.
    CodeOnly,
    /// Only changes to the game's files on disk in it.
    DiskChangesOnly,
    Empty,
    /// None of its files can be used ([`Scan::set_aside`]).
    NoFileLeft,
}

impl Status {
    /// The fixed word of the log and the report.
    pub const fn name(self) -> &'static str {
        match self {
            Status::Candidate => "candidate",
            Status::Active => "active",
            Status::NotYet => "not_used_yet",
            Status::Off => "disabled",
            Status::Parked => "parked",
            Status::Held => "held_off",
            Status::NotThisStart => "not_this_start",
            Status::Unreadable => "invalid_manifest",
            Status::OtherTarget => "skipped_target",
            Status::NeedsNewerProgram => "needs_newer_program",
            Status::MissingDependency => "missing_dependency",
            Status::DeclaredConflict => "declared_conflict",
            Status::DuplicateId => "duplicate_id",
            Status::CodeOnly => "code_only",
            Status::DiskChangesOnly => "static_only",
            Status::Empty => "empty",
            Status::NoFileLeft => "no_file_left",
        }
    }

    /// Whether the player's switch decides over it. Not where its id is not
    /// its own (another folder has it) or not known (its manifest is broken),
    /// nor where there is nothing to use.
    pub const fn can_switch(self) -> bool {
        !matches!(self, Status::Candidate | Status::Unreadable | Status::DuplicateId | Status::CodeOnly | Status::DiskChangesOnly | Status::Empty)
    }
}

/// One mod of the folder.
#[derive(Clone, Debug)]
pub struct Mod {
    /// Its folder's or zip's name in the mods folder.
    pub folder: String,
    /// Where its files are read from (for a zip: where it is unpacked).
    pub root: PathBuf,
    pub from_zip: bool,
    /// A zip that is not unpacked yet.
    pub unpack_pending: bool,
    pub parked: bool,
    /// What the player's switch says ([`LoadOrder::wants`]); whether it can be
    /// used is its `status`.
    pub wanted: bool,
    pub manifest: Manifest,
    pub status: Status,
    /// What the player is told about it.
    pub said: Vec<Said>,
    pub shape: Shape,
    pub files: Vec<FileEntry>,
    pub code: Vec<String>,
    pub has_edits: bool,
    pub has_scripts: bool,
}

impl Mod {
    /// The name in sentences.
    pub fn shown(&self) -> String {
        if self.manifest.name.is_empty() { manifest::stem(&self.folder).to_owned() } else { self.manifest.name.clone() }
    }

    pub(crate) fn leave_out(&mut self, status: Status, said: Said) {
        self.status = status;
        self.said.insert(0, said);
    }

    pub fn count(&self, layer: Layer) -> usize {
        self.files.iter().filter(|f| f.layer == layer).count()
    }

    pub fn bytes(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }
}

/// A replaced file: whose it is and where it lies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// Index into [`Scan::mods`].
    pub owner: usize,
    pub path: PathBuf,
    pub size: u64,
}

/// Two or more mods with one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub layer: Layer,
    pub key: String,
    pub winner: usize,
    /// In the order they lost.
    pub losers: Vec<usize>,
}

/// The table the seams read: built once, before the title starts.
#[derive(Clone, Debug, Default)]
pub struct Index {
    pub data: HashMap<String, Source>,
    pub stream: HashMap<String, Source>,
    pub files: HashMap<String, Source>,
    /// A streamed file by its bare name (`stem.ext`) to its key in `stream`.
    pub stream_names: HashMap<String, String>,
}

impl Index {
    pub fn is_empty(&self) -> bool {
        self.data.is_empty() && self.stream.is_empty() && self.files.is_empty()
    }

    pub fn layer(&self, layer: Layer) -> &HashMap<String, Source> {
        match layer {
            Layer::Data => &self.data,
            Layer::Stream => &self.stream,
            Layer::Files => &self.files,
        }
    }

    fn layer_mut(&mut self, layer: Layer) -> &mut HashMap<String, Source> {
        match layer {
            Layer::Data => &mut self.data,
            Layer::Stream => &mut self.stream,
            Layer::Files => &mut self.files,
        }
    }

    /// The replacement of the title's `device:/path` (any case, `/` or `\`).
    pub fn data_for(&self, title_path: &str) -> Option<&Source> {
        if self.data.is_empty() {
            return None;
        }
        let parts = layout::safe_relative(&title_path.replace(':', ""))?;
        self.data.get(&parts.join("/").to_ascii_lowercase())
    }
}

/// How the folder is read.
#[derive(Clone, Debug)]
pub struct Mode<'a> {
    /// Unpack zips that are not unpacked yet (writes inside the mods folder).
    pub unpack: bool,
    /// This start runs without mods.
    pub no_mods: bool,
    /// The layers this program serves; files of another layer are named as
    /// not used yet.
    pub served: &'a [Layer],
}

/// The folder as read.
#[derive(Clone, Debug)]
pub struct Scan {
    /// Every mod found, by folder name.
    pub mods: Vec<Mod>,
    /// The mods in use, first to last: the last wins a shared file.
    pub order: Vec<usize>,
    pub index: Index,
    pub conflicts: Vec<Conflict>,
    /// What the player is told about the folder as a whole.
    pub notes: Vec<Said>,
    pub held: bool,
    pub used_load_order_file: bool,
}

impl Scan {
    pub fn active(&self) -> impl Iterator<Item = &Mod> {
        self.order.iter().map(|&i| &self.mods[i])
    }

    /// Sets aside the files of the mods in use for which `refused` has a
    /// sentence: they are neither used nor stand in the way of another mod's.
    /// A mod without a file of a kind in `served` after that is not in use.
    pub fn set_aside(&mut self, served: &[Layer], mut refused: impl FnMut(usize, &Mod, &FileEntry) -> Option<Said>) {
        for &i in &self.order {
            let (mut kept, mut said) = (Vec::new(), Vec::new());
            for file in &self.mods[i].files {
                match refused(i, &self.mods[i], file) {
                    Some(why) => said.push(why),
                    None => kept.push(file.clone()),
                }
            }
            if said.is_empty() {
                continue;
            }
            let m = &mut self.mods[i];
            m.files = kept;
            m.said.append(&mut said);
            if m.files.is_empty() {
                let said = Said::new(texts::NO_FILE_LEFT).with("mod", m.shown());
                m.leave_out(Status::NoFileLeft, said);
            } else if !m.files.iter().any(|f| served.contains(&f.layer)) {
                m.status = Status::NotYet;
            }
        }
        self.order.retain(|&i| self.mods[i].status == Status::Active);
        self.fill_table(served);
    }

    /// The table of the mods in use: a later mod takes a shared file, and the
    /// clash is kept.
    fn fill_table(&mut self, served: &[Layer]) {
        (self.index, self.conflicts) = (Index::default(), Vec::new());
        for &i in &self.order {
            let m = &self.mods[i];
            for file in m.files.iter().filter(|f| served.contains(&f.layer)) {
                let source = Source { owner: i, path: file.rel.split('/').fold(m.root.clone(), |p, part| p.join(part)), size: file.size };
                if let Some(before) = self.index.layer_mut(file.layer).insert(file.key.clone(), source) {
                    match self.conflicts.iter_mut().find(|c| c.layer == file.layer && c.key == file.key) {
                        Some(c) => {
                            c.losers.push(c.winner);
                            c.winner = i;
                        }
                        None => self.conflicts.push(Conflict { layer: file.layer, key: file.key.clone(), winner: i, losers: vec![before.owner] }),
                    }
                }
                if file.layer == Layer::Stream {
                    self.index.stream_names.insert(layout::stream_name(&file.key).to_owned(), file.key.clone());
                }
            }
        }
    }

    /// What becomes of mod `at` at the next start, in a few words.
    pub fn state_of(&self, at: usize) -> Said {
        let text = match self.mods[at].status {
            Status::Active if self.order.len() > 1 => {
                let place = self.order.iter().position(|&i| i == at).map_or(0, |rank| rank + 1);
                return Said::new(texts::STATE_IN_ORDER).with("place", place.to_string()).with("count", self.order.len().to_string());
            }
            Status::Active => texts::STATE_USED,
            Status::NotYet => texts::STATE_NOT_YET,
            Status::Off | Status::Parked => texts::STATE_OFF,
            Status::Held => texts::STATE_HELD,
            Status::NotThisStart => texts::STATE_NOT_THIS_START,
            _ => texts::STATE_LEFT_OUT,
        };
        Said::new(text)
    }

    /// Why mod `at` is not used, what of it is not, and which mods take files
    /// from it (one sentence a mod; [`Scan::sentences`] names each file).
    pub fn reasons(&self, at: usize) -> Vec<Said> {
        let mut taken: std::collections::BTreeMap<usize, usize> = std::collections::BTreeMap::new();
        for c in self.conflicts.iter().filter(|c| c.losers.contains(&at)) {
            *taken.entry(c.winner).or_default() += 1;
        }
        let taken = taken.into_iter().map(|(winner, count)| Said::new(texts::FILES_TAKEN).with("count", count.to_string()).with("other", self.mods[winner].shown()));
        self.mods[at].said.iter().cloned().chain(taken).collect()
    }

    /// Every sentence for the player: the folder's, each mod's, each conflict's.
    pub fn sentences(&self) -> Vec<String> {
        let mut out: Vec<String> = self.notes.iter().map(Said::sentence).collect();
        for m in &self.mods {
            out.extend(m.said.iter().map(Said::sentence));
        }
        for c in &self.conflicts {
            for &loser in &c.losers {
                let said = Said::new(texts::SAME_FILE).with("winner", self.mods[c.winner].shown()).with("loser", self.mods[loser].shown()).with("file", format!("{}/{}", c.layer.name(), c.key));
                out.push(said.sentence());
            }
        }
        out
    }
}

/// Reads one mod. `unpack`: whether a zip that is not unpacked yet is
/// unpacked now, asked once its manifest is known.
pub(crate) fn read_mod(mods_dir: &Path, folder: &str, path: &Path, is_zip: bool, unpack: impl Fn(&Mod) -> bool) -> Mod {
    let parked = folder.to_ascii_lowercase().ends_with(PARKED);
    let mut m = Mod {
        folder: folder.to_owned(),
        root: path.to_path_buf(),
        from_zip: is_zip,
        unpack_pending: false,
        parked,
        wanted: !parked,
        manifest: Manifest::of_folder(folder),
        status: Status::Candidate,
        said: Vec::new(),
        shape: Shape::Nothing,
        files: Vec::new(),
        code: Vec::new(),
        has_edits: false,
        has_scripts: false,
    };
    let shown = m.shown();
    let mut packed = None;
    let (tree, skipped, manifest_text) = if is_zip {
        let archive = match zip::Archive::open(path) {
            Ok(a) => a,
            Err(zip::Refused(what)) => {
                m.leave_out(Status::Unreadable, Said::new(texts::ZIP_NOT_READ).with("mod", shown).with("what", what));
                return m;
            }
        };
        let dest = match zip::unpacked_dir(mods_dir, path) {
            Ok(d) => d,
            Err(e) => {
                m.leave_out(Status::Unreadable, Said::new(texts::ZIP_NOT_READ).with("mod", shown).with("what", e.to_string()));
                return m;
            }
        };
        m.unpack_pending = !zip::unpacked(&dest);
        m.root = dest;
        let tree = archive.tree();
        // `mod.json` at the top, or inside the one folder that wraps everything.
        let entry = archive.entries.iter().filter(|e| e.rel.rsplit('/').next().is_some_and(|n| n.eq_ignore_ascii_case(manifest::FILE))).min_by_key(|e| e.rel.matches('/').count());
        let text = entry.filter(|e| e.size <= json::MAX_BYTES as u64).and_then(|e| {
            let mut file = std::fs::File::open(path).ok()?;
            archive.read(&mut file, e).ok().map(|b| String::from_utf8_lossy(&b).into_owned())
        });
        packed = Some(archive);
        (tree, layout::Skipped::default(), text)
    } else {
        let (tree, skipped) = match layout::walk(path) {
            Ok(t) => t,
            Err(e) => {
                m.leave_out(Status::Unreadable, Said::new(texts::FOLDER_NOT_READ).with("mod", shown).with("what", e.to_string()));
                return m;
            }
        };
        let entry = tree.iter().filter(|f| f.rel.rsplit('/').next().is_some_and(|n| n.eq_ignore_ascii_case(manifest::FILE)) && f.rel.matches('/').count() <= 1).min_by_key(|f| f.rel.matches('/').count());
        let text = entry.filter(|f| f.size <= json::MAX_BYTES as u64).and_then(|f| std::fs::read(f.rel.split('/').fold(path.to_path_buf(), |p, part| p.join(part))).ok()).map(|b| String::from_utf8_lossy(&b).into_owned());
        (tree, skipped, text)
    };
    if let Some(text) = manifest_text {
        match Manifest::parse(&text, folder) {
            Ok(manifest) => m.manifest = manifest,
            Err(said) => {
                m.leave_out(Status::Unreadable, said);
                return m;
            }
        }
    }
    let shown = m.shown();
    let collected = layout::collect(&shown, &m.manifest, &tree, &skipped);
    m.shape = collected.shape;
    m.files = collected.files;
    m.said = collected.said;
    m.code = collected.code;
    m.has_edits = collected.has_edits;
    m.has_scripts = collected.has_scripts;
    if m.files.is_empty() && !m.has_edits && !m.has_scripts {
        if let Some(file) = m.manifest.code_entry.clone().or_else(|| m.code.first().cloned()) {
            m.leave_out(Status::CodeOnly, Said::new(texts::ONLY_CODE).with("mod", shown).with("file", file));
        } else if collected.disk_changes > 0 || m.manifest.archive_patches > 0 {
            m.leave_out(Status::DiskChangesOnly, Said::new(texts::ONLY_ARCHIVE_PATCHES).with("mod", shown));
        } else {
            m.leave_out(Status::Empty, Said::new(texts::NOTHING_INSIDE).with("mod", shown));
        }
    }
    if let Some(archive) = packed.filter(|_| m.unpack_pending && m.status == Status::Candidate && unpack(&m)) {
        match archive.unpack(&m.root) {
            Ok(()) => m.unpack_pending = false,
            Err(zip::Refused(what)) => {
                let said = Said::new(texts::ZIP_NOT_READ).with("mod", m.shown()).with("what", what);
                m.leave_out(Status::Unreadable, said);
            }
        }
    }
    m
}

/// Reads the mods folder. Writes nothing unless `mode.unpack` (then only
/// inside the folder's own `.enginehook`). A folder that does not exist is an
/// empty one.
pub fn scan(mods_dir: &Path, target: &Target, mode: &Mode) -> Scan {
    read_folder(mods_dir, target, mode, held::is_held(mods_dir))
}

/// The folder as the next start will find it, by the same rules; writes
/// nothing. `running`: a game uses the folder now, so the mark of its start is
/// not yet that of a game that stopped on the way.
pub fn preview(mods_dir: &Path, target: &Target, served: &[Layer], running: bool) -> Scan {
    let held = held::is_held(mods_dir) || !running && held::is_marked(mods_dir);
    read_folder(mods_dir, target, &Mode { unpack: false, no_mods: false, served }, held)
}

fn read_folder(mods_dir: &Path, target: &Target, mode: &Mode, held: bool) -> Scan {
    let mut out = Scan { mods: Vec::new(), order: Vec::new(), index: Index::default(), conflicts: Vec::new(), notes: Vec::new(), held, used_load_order_file: false };

    // 1. Every folder and zip, by name; hidden names are skipped.
    let mut names: Vec<(String, PathBuf, bool)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(mods_dir) {
        for entry in entries.flatten() {
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else { continue };
            if name.starts_with('.') {
                continue;
            }
            let path = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&path) else { continue };
            let lower = name.to_ascii_lowercase();
            if meta.file_type().is_symlink() {
                continue;
            } else if meta.is_dir() {
                names.push((name, path, false));
            } else if lower.ends_with(".zip") || lower.ends_with(".zip.disabled") {
                names.push((name, path, true));
            } else if lower.ends_with(".exe") {
                // A .dll or .asi that lies here is the program's to list.
                out.notes.push(Said::new(texts::LOOSE_CODE).with("file", name));
            }
        }
    }
    names.sort_by_key(|(name, _, _)| (name.to_ascii_lowercase(), name.clone()));

    let order = match LoadOrder::read(mods_dir) {
        Ok(Some(order)) => {
            out.used_load_order_file = true;
            order
        }
        Ok(None) => LoadOrder::default(),
        Err(fault) => {
            out.notes.push(Said::new(texts::ORDER_NOT_READ).with("line", fault.line.to_string()).with("what", fault.what));
            LoadOrder::default()
        }
    };
    // A mod that is off is not unpacked: that is work and room for nothing.
    let unpack = |m: &Mod| mode.unpack && !mode.no_mods && !held && order.wants(m);
    out.mods = names.iter().map(|(name, path, is_zip)| read_mod(mods_dir, name, path, *is_zip, unpack)).collect();
    let chosen = order::resolve(&mut out.mods, &order, target, &mut out.notes);

    if out.held || mode.no_mods {
        if !chosen.is_empty() {
            out.notes.insert(0, Said::new(if out.held { texts::HELD_OFF } else { texts::NO_MODS_ONCE }));
        }
        for &i in &chosen {
            out.mods[i].status = if out.held { Status::Held } else { Status::NotThisStart };
        }
        return out;
    }

    // 8. The mods in use, and the table of their files.
    let mut used = Vec::with_capacity(chosen.len());
    for &i in &chosen {
        let served = out.mods[i].files.iter().any(|f| mode.served.contains(&f.layer));
        out.mods[i].status = if served { Status::Active } else { Status::NotYet };
        if served {
            used.push(i);
        }
        for layer in Layer::ALL {
            let count = out.mods[i].count(layer);
            if count > 0 && !mode.served.contains(&layer) {
                let said = Said::new(texts::NOT_YET_KIND).with("mod", out.mods[i].shown()).with("count", count.to_string()).with("layer", layer.name());
                out.mods[i].said.push(said);
            }
        }
    }
    out.order = used;
    out.fill_table(mode.served);
    out
}

/// The list to change. A copy of one that makes no sense is kept beside the
/// new one (`load_order.json.old1`): it is the player's own work. One that
/// cannot be opened is an error, and nothing changes.
fn order_to_change(mods_dir: &Path) -> std::io::Result<LoadOrder> {
    match LoadOrder::read(mods_dir) {
        Ok(order) => Ok(order.unwrap_or_default()),
        Err(_) => {
            let old = std::fs::read(mods_dir.join(order::FILE))?;
            let kept = (1..).map(|i| mods_dir.join(format!("{}.old{i}", order::FILE))).find(|p| !p.exists());
            enginehook_contract::durable::save(&kept.ok_or(std::io::ErrorKind::AlreadyExists)?, old)?;
            Ok(LoadOrder::default())
        }
    }
}

/// The player switches the mod `id` on or off: written to `load_order.json`.
/// `known`: the ids of the folder's mods by folder name ([`Scan::mods`]). Each
/// gets its line, because a mod with a line comes before those without: the
/// switch alone would move the mod.
pub fn set_enabled(mods_dir: &Path, known: &[String], id: &str, on: bool) -> std::io::Result<()> {
    let mut order = order_to_change(mods_dir)?.with_all(known);
    order.set_enabled(id, on);
    order.write(mods_dir)
}

/// The player moves the mod `id` one place: `by` -1 earlier, 1 later (a later
/// mod wins). `in_use` is the order shown, so that every mod has a line.
pub fn shift(mods_dir: &Path, in_use: &[String], id: &str, by: i32) -> std::io::Result<bool> {
    let mut order = order_to_change(mods_dir)?.with_all(in_use);
    let moved = order.shift(id, by);
    if moved {
        order.write(mods_dir)?;
    }
    Ok(moved)
}
