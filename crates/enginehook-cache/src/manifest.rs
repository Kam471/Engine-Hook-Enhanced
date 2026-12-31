//! `cache.toml`: the root manifest and one per cache kind.
//!
//! The root directory is passed in by the caller. A kind keeps one folder per
//! identity ([`crate::generation`]): asking another identity never touches
//! what an earlier one stored. An unknown root layout is refused, not deleted.
//!
//! The manifest of a kind is there twice ([`COPY`]), each with a checksum of
//! what it says, and no open removes a folder because of it: data whose owner
//! nothing names is a stop, which the kind's converter settles before its first
//! open ([`Unnamed`]).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use enginehook_contract::refusal::Refusal;
use serde::{Deserialize, Serialize};

use crate::generation;
use crate::refusals::{CACHE_IDENTITY_LOST, CACHE_IDENTITY_UNREAD, CACHE_IO, CACHE_LAYOUT_UNKNOWN, CACHE_MANIFEST_INVALID};

pub const ROOT_LAYOUT_VERSION: u32 = 1;
const FILE: &str = "cache.toml";
/// The kind's manifest once more. Earlier programs do not know it.
const COPY: &str = "cache.toml.copy";

/// What produced a cache: the game image and the converter/translator.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identity {
    pub image_hash: String,
    pub producer: String,
    pub producer_version: String,
}

impl Identity {
    /// A checksum of the three fields: the name of a side folder ends with it,
    /// and a manifest proves itself with it.
    pub(crate) fn digest(&self) -> u64 {
        let mut text = Vec::new();
        for field in [&self.image_hash, &self.producer, &self.producer_version] {
            text.extend_from_slice(&(field.len() as u64).to_le_bytes());
            text.extend_from_slice(field.as_bytes());
        }
        crate::checksum::checksum(&text)
    }
}

#[derive(Serialize, Deserialize)]
struct RootFile {
    layout_version: u32,
    #[serde(flatten)]
    identity: Identity,
}

/// The manifest of a kind. Earlier programs read the identity and pass over `check`.
#[derive(Serialize, Deserialize)]
struct KindFile {
    #[serde(flatten)]
    identity: Identity,
    /// [`Identity::digest`] in 16 hex digits; none in a file of an earlier program.
    check: Option<String>,
}

fn write_atomic(path: &Path, text: &str) -> Result<(), Refusal> {
    let tmp = path.with_extension("toml.tmp");
    enginehook_contract::durable::replace(&tmp, path, &[text.as_bytes()]).map_err(|_| CACHE_IO)
}

fn read_text(path: &Path) -> Result<Option<String>, Refusal> {
    match fs::read_to_string(path) {
        Ok(t) => Ok(Some(t)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(CACHE_IO),
    }
}

/// Validates or creates the root manifest. A different layout version is
/// refused; a different image/producer is recorded (each kind decides for
/// itself whether it survives).
pub fn prepare_root(root: &Path, identity: &Identity) -> Result<(), Refusal> {
    fs::create_dir_all(root).map_err(|_| CACHE_IO)?;
    let path = root.join(FILE);
    if let Some(text) = read_text(&path)? {
        let file: RootFile = toml::from_str(&text).map_err(|_| CACHE_MANIFEST_INVALID)?;
        if file.layout_version != ROOT_LAYOUT_VERSION {
            return Err(CACHE_LAYOUT_UNKNOWN);
        }
        if file.identity == *identity {
            return Ok(());
        }
    }
    let file = RootFile { layout_version: ROOT_LAYOUT_VERSION, identity: identity.clone() };
    let text = toml::to_string(&file).map_err(|_| CACHE_MANIFEST_INVALID)?;
    write_atomic(&path, &text)
}

/// What one of the two manifests of a kind says.
enum Said {
    /// Its checksum is right.
    Proven(Identity),
    /// No checksum: an earlier program wrote it.
    Plain(Identity),
    /// There is none, or it is damaged.
    Nothing,
    /// The system does not give it: another program holds it, or the disk fails.
    Unread(std::io::Error),
}

fn said(path: &Path) -> Said {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Said::Nothing,
        Err(error) => return Said::Unread(error),
    };
    let Some(file) = std::str::from_utf8(&bytes).ok().and_then(|text| toml::from_str::<KindFile>(text).ok()) else { return Said::Nothing };
    match file.check {
        None => Said::Plain(file.identity),
        Some(check) if check == format!("{:016x}", file.identity.digest()) => Said::Proven(file.identity),
        Some(_) => Said::Nothing,
    }
}

/// The identity the manifests in `dir` name; `None` when both are missing or
/// damaged. One that could not be read proves nothing: without the other it is
/// `cache-identity-unread`.
pub(crate) fn read_identity(dir: &Path) -> Result<Option<Identity>, Refusal> {
    named_by(dir).map_err(|error| {
        tracing::warn!(folder = %dir.display(), %error, "cache: a manifest could not be read");
        CACHE_IDENTITY_UNREAD
    })
}

fn named_by(dir: &Path) -> std::io::Result<Option<Identity>> {
    let file = said(&dir.join(FILE));
    if let Said::Proven(identity) = file {
        return Ok(Some(identity));
    }
    match (file, said(&dir.join(COPY))) {
        (_, Said::Proven(identity)) | (Said::Plain(identity), _) | (_, Said::Plain(identity)) => Ok(Some(identity)),
        (Said::Unread(error), _) | (_, Said::Unread(error)) => Err(error),
        _ => Ok(None),
    }
}

/// How long [`wait_readable`] waits: a virus scanner or a backup holds a file
/// this small for a moment.
const PATIENCE: Duration = Duration::from_secs(5);
/// Windows tells nobody that a file is free again: it is asked this often.
const ASK_EVERY: Duration = Duration::from_millis(100);

/// Waits a few seconds while the manifests of the folders of `kind`
/// cannot be read: `identity` may be in any of them, or take one over. The open after it answers, `cache-identity-unread` included.
/// For the preparation before play, once a kind.
pub fn wait_readable(root: &Path, kind: &str, identity: &Identity) {
    wait_for(root, kind, identity, PATIENCE);
}

fn wait_for(root: &Path, kind: &str, identity: &Identity, patience: Duration) {
    let begun = Instant::now();
    let own = generation::current_dir(root, kind, identity).ok().flatten();
    let folders = match own {
        Some(dir) => vec![dir],
        None if root.is_dir() => generation::by_use(root, kind).unwrap_or_default().into_iter().map(|name| root.join(name)).collect(),
        None => Vec::new(),
    };
    while folders.iter().any(|dir| named_by(dir).is_err()) && begun.elapsed() < patience {
        std::thread::sleep(ASK_EVERY);
    }
}

/// Makes both manifests of the folder `dir` name `identity`; one that does
/// already is not written. The copy is on the disk before the file is touched:
/// at every moment one of the two is whole.
pub(crate) fn write_identity(dir: &Path, identity: &Identity) -> Result<(), Refusal> {
    let file = KindFile { identity: identity.clone(), check: Some(format!("{:016x}", identity.digest())) };
    let text = toml::to_string(&file).map_err(|_| CACHE_MANIFEST_INVALID)?;
    let write = |name: &str| {
        let path = dir.join(name);
        if fs::read(&path).is_ok_and(|have| have == text.as_bytes()) {
            return Ok(());
        }
        let tmp = dir.join(format!("{name}.tmp"));
        enginehook_contract::durable::replace_landed(&tmp, &path, &[text.as_bytes()]).map_err(|e| crate::store::refusal_of(&e))
    };
    let copy = write(COPY);
    write(FILE).and(copy)
}

/// The bytes of `dir` that are not its manifests'.
fn data(dir: &Path) -> Result<u64, Refusal> {
    if !dir.exists() {
        return Ok(0);
    }
    let mut total = 0;
    for entry in fs::read_dir(dir).map_err(|_| CACHE_IO)? {
        let entry = entry.map_err(|_| CACHE_IO)?;
        if !entry.file_name().to_string_lossy().starts_with(FILE) {
            let meta = entry.metadata().map_err(|_| CACHE_IO)?;
            total += if meta.is_dir() { generation::size(&entry.path())? } else { meta.len() };
        }
    }
    Ok(total)
}

/// The bytes of data in `dir` when neither its manifests (`have`) nor its name say
/// that they are `identity`'s; 0: there is none, or its name says so.
fn unnamed(dir: &Path, kind: &str, identity: &Identity, have: Option<&Identity>) -> Result<u64, Refusal> {
    // The name of a side folder is made from its identity.
    if have == Some(identity) || (have.is_none() && generation::is_side_of(dir, kind, identity)) { Ok(0) } else { data(dir) }
}

/// The folder an open of `kind` for `identity` would use, when it holds data
/// and nothing says whose: an open is [`CACHE_IDENTITY_LOST`]. Its converter
/// looks into it ([`crate::AssetStore::open_unnamed`]) and ends it one of two
/// ways. Holds the kind's lock.
pub struct Unnamed {
    root: PathBuf,
    kind: String,
    identity: Identity,
    dir: PathBuf,
    _lock: fs::File,
}

impl Unnamed {
    /// `None`: an open finds its folder. Changes nothing.
    pub fn find(root: &Path, kind: &str, identity: &Identity) -> Result<Option<Self>, Refusal> {
        let look = || -> Result<Option<PathBuf>, Refusal> {
            let dir = generation::kind_dir(root, kind, identity)?;
            let have = read_identity(&dir)?;
            Ok((unnamed(&dir, kind, identity, have.as_ref())? > 0).then_some(dir))
        };
        if look()?.is_none() {
            return Ok(None);
        }
        let lock = crate::lock_kind(root, kind)?;
        Ok(look()?.map(|dir| Self { root: root.to_owned(), kind: kind.to_owned(), identity: identity.clone(), dir, _lock: lock }))
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The data is the asked identity's: the manifests say so again. `damaged`:
    /// some of its payloads differ from their checksum, so the next open for
    /// writing reads them all.
    pub fn name(self, damaged: bool) -> Result<(), Refusal> {
        if damaged {
            crate::store::mark_unchecked(&self.dir)?;
        }
        write_identity(&self.dir, &self.identity)
    }

    /// The data is of no use: the folder is one being removed from now on
    /// ([`crate::remove_set_aside`]), and the next open starts an empty one.
    pub fn set_aside(self) -> Result<(), Refusal> {
        generation::set_aside(&self.root, &self.kind, &self.dir)
    }
}

/// Returns the folder of `kind` for `identity` ([`generation::kind_dir`]),
/// created with its manifests on first use, and records it as the last used.
/// The folder of another identity is left as it is. One that holds data and
/// that nothing names is `cache-identity-lost`: nothing in it is changed.
pub fn prepare_kind(root: &Path, kind: &str, identity: &Identity) -> Result<PathBuf, Refusal> {
    let dir = generation::kind_dir(root, kind, identity)?;
    let have = read_identity(&dir)?;
    if have.as_ref() == Some(identity) {
        // The store is known: it opens without its second manifest too.
        if let Err(refusal) = write_identity(&dir, identity) {
            tracing::warn!(refusal = refusal.name(), folder = %dir.display(), "cache: the manifests of a store could not be brought up to date");
        }
    } else {
        let bytes = unnamed(&dir, kind, identity, have.as_ref())?;
        if bytes > 0 {
            tracing::error!(refusal = CACHE_IDENTITY_LOST.name(), folder = %dir.display(), bytes, says = ?have, wanted = ?identity, "cache: nothing says whose the data in this folder is, and nothing in it was changed: the next preparation finds it out");
            return Err(CACHE_IDENTITY_LOST);
        }
        let named = have.is_none() && generation::is_side_of(&dir, kind, identity) && data(&dir)? > 0;
        fs::create_dir_all(&dir).map_err(|_| CACHE_IO)?;
        write_identity(&dir, identity)?;
        if named {
            tracing::warn!(folder = %dir.display(), "cache: the lost manifests of a store were written again from its folder's name");
        }
    }
    generation::note_use(root, kind, &dir)?;
    Ok(dir)
}

/// For a kind whose folder can say by something else than its manifests whose
/// it is: when both are lost and `proves` accepts the folder, they are written
/// again for `identity`. True when it did. Takes no lock, as [`adopt_kind`].
pub fn claim_kind(root: &Path, kind: &str, identity: &Identity, proves: &dyn Fn(&Path) -> bool) -> Result<bool, Refusal> {
    let dir = generation::kind_dir(root, kind, identity)?;
    if !dir.is_dir() || read_identity(&dir)?.is_some() || !proves(&dir) {
        return Ok(false);
    }
    write_identity(&dir, identity)?;
    tracing::warn!(folder = %dir.display(), "cache: the lost manifests of a store were written again from its stamp");
    Ok(true)
}

/// What [`adopt_kind`] found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Adopted {
    /// Nothing to adopt, and no `<root>/<kind>` that says whose it is.
    Absent,
    /// A folder of the kind already names `identity`.
    Current,
    /// A folder named this earlier identity, which `adopts` accepted:
    /// it now names `identity` and every file in it stays.
    From(Identity),
    /// The manifest names an identity `adopts` refused: untouched (the next
    /// open starts a generation beside it).
    Refused(Identity),
}

/// Says of a folder and the earlier identity its manifests name whether its entries
/// are valid under today's.
pub type Adopts<'a> = &'a dyn Fn(&Path, &Identity) -> bool;

/// The folder an [`adopt_kind`] would take, with the identity it names now: the
/// last used of those `adopts` accepts, whatever its name. `None`: `identity` has a
/// folder already, or there is none to take. Changes nothing.
fn earlier(root: &Path, kind: &str, identity: &Identity, adopts: Adopts<'_>) -> Result<Option<(PathBuf, Identity)>, Refusal> {
    if !root.is_dir() {
        return Ok(None);
    }
    let asked = generation::kind_dir(root, kind, identity)?;
    if read_identity(&asked)?.as_ref() == Some(identity) {
        return Ok(None);
    }
    let own = generation::side_name(kind, identity);
    let own_is_there = root.join(&own).exists();
    for name in generation::by_use(root, kind)? {
        // Its own side folder names another only when an adoption was cut after its rename.
        if own_is_there && name != own {
            continue;
        }
        let dir = root.join(name);
        if let Some(have) = read_identity(&dir)?.filter(|have| have != identity && adopts(&dir, have)) {
            return Ok(Some((dir, have)));
        }
    }
    Ok(None)
}

/// The folder an open of `kind` for `identity` gets once [`adopt_kind`] ran, as it is
/// named now. For who only looks. Changes nothing.
pub fn adopted_dir(root: &Path, kind: &str, identity: &Identity, adopts: Adopts<'_>) -> Result<PathBuf, Refusal> {
    match earlier(root, kind, identity, adopts)? {
        Some((dir, _)) => Ok(dir),
        None => generation::kind_dir(root, kind, identity),
    }
}

/// Passes a store of an earlier identity on to `identity` without touching its
/// data: when `identity` has no folder yet and a folder of the kind names an
/// earlier identity that `adopts` accepts, its manifests are rewritten to name
/// `identity`. A side folder is first renamed after its new owner; cut between the
/// two, the next call ends it. For a kind whose entries stay valid under a new
/// identity: a field that no longer belongs in it, or a new kind of entry beside
/// those there, which the programs of the earlier identity do not know. `adopts` must
/// accept only identities whose entries are valid under `identity`'s rules: an
/// adopted entry is served. Takes no lock: call it under the kind's lock or before
/// any open.
pub fn adopt_kind(root: &Path, kind: &str, identity: &Identity, adopts: Adopts<'_>) -> Result<Adopted, Refusal> {
    let Some((dir, have)) = earlier(root, kind, identity, adopts)? else {
        return Ok(match read_identity(&root.join(kind))? {
            None => Adopted::Absent,
            Some(plain) if plain == *identity || generation::kind_dir(root, kind, identity)?.exists() => Adopted::Current,
            Some(plain) => Adopted::Refused(plain),
        });
    };
    let own = root.join(generation::side_name(kind, identity));
    let dir = if dir == root.join(kind) || dir == own {
        dir
    } else {
        generation::rename_kept(&dir, &own)?;
        own
    };
    write_identity(&dir, identity)?;
    generation::note_use(root, kind, &dir)?;
    Ok(Adopted::From(have))
}

#[cfg(test)]
#[path = "manifest/tests.rs"]
mod tests;
