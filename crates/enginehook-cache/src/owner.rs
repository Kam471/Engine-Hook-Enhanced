//! Of which original an entry of the asset store was made, and which entries no
//! original asks for any more.
//!
//! An [`Owner`] is the 56 bits a manifest record has free behind its kind
//! ([`crate::table`]): 28 of the original's path, 27 of its identity (path, size and
//! write time), one for an entry play asked for by itself. An earlier program wrote
//! zeros there and reads over them: [`Owner::NONE`].
//!
//! A conversion says of each entry it meets whose it is ([`crate::AssetStore::claim`])
//! and, when it has gone through everything it had to, has the others removed
//! ([`crate::AssetStore::sweep`]) by the rule of [`Originals`]. What was made of an
//! original that is not there stays: nothing says that it is of no use.

const IDENTITY_BITS: u32 = 27;
const PATH_BITS: u32 = 28;
const LISTED: u64 = 1 << (IDENTITY_BITS + PATH_BITS);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Owner(u64);

impl Owner {
    /// Nothing is known of it.
    pub const NONE: Self = Self(0);
    /// It had none, and stays: something may still ask for it ([`Originals::new`]). No path has the bits 0 ([`Owner::of`]).
    pub(crate) const LOST: Self = Self(1);

    /// The original at `path` under the title's folder (any separator, ASCII case
    /// ignored) with this `identity`.
    pub fn of(path: &str, identity: u64) -> Self {
        let path = path.trim_start_matches(['\\', '/']).replace('/', "\\").to_ascii_lowercase();
        let path = (xxhash_rust::xxh3::xxh3_64(path.as_bytes()) >> (u64::BITS - PATH_BITS)).max(1);
        Self(path << IDENTITY_BITS | identity >> (u64::BITS - IDENTITY_BITS))
    }

    /// The same original; the entry is one play asked for that going through the
    /// original does not find.
    pub fn listed(self) -> Self {
        Self(self.0 | LISTED)
    }

    pub(crate) fn bytes(self) -> [u8; 7] {
        let [a, b, c, d, e, f, g, _] = self.0.to_le_bytes();
        [a, b, c, d, e, f, g]
    }

    pub(crate) fn from_bytes(b: &[u8]) -> Self {
        let mut all = [0; 8];
        all[..7].copy_from_slice(&b[..7]);
        Self(u64::from_le_bytes(all))
    }

    pub(crate) fn word(self) -> u64 {
        self.0
    }

    pub(crate) fn from_word(word: u64) -> Self {
        Self(word)
    }

    fn path(self) -> u64 {
        (self.0 & !LISTED) >> IDENTITY_BITS
    }
}

/// The originals a conversion found.
pub struct Originals {
    /// Each one, and whether all of it was gone through.
    there: Vec<(Owner, bool)>,
    all: bool,
    wanted: bool,
}

impl Originals {
    /// `there`: every original that is there, and whether all of it was gone through,
    /// each entry it asks for claimed. `wanted`: entries nothing is known of may still
    /// be of use: play asks for such by itself, or an original that the last conversion
    /// had is not there, or nothing says which those were.
    pub fn new(there: impl IntoIterator<Item = (Owner, bool)>, wanted: bool) -> Self {
        let there: Vec<(Owner, bool)> = there.into_iter().collect();
        Self { all: there.iter().all(|(_, whole)| *whole), there, wanted }
    }

    /// What becomes of an entry nobody claimed whose record names `owner` (pure):
    /// its owner from now on, or `None`, it goes.
    pub(crate) fn unclaimed(&self, owner: Owner) -> Option<Owner> {
        if owner == Owner::NONE {
            return match (self.all, self.wanted) {
                (true, false) => None,
                (true, true) => Some(Owner::LOST),
                (false, _) => Some(owner),
            };
        }
        let of = Owner(owner.0 & !LISTED);
        match self.there.iter().find(|(there, _)| *there == of) {
            Some((_, whole)) => (!whole || owner != of).then_some(owner),
            // Another size or time under the same path: it was replaced.
            None => (!self.there.iter().any(|(there, _)| there.path() == of.path())).then_some(owner),
        }
    }
}

/// What [`crate::AssetStore::sweep`] removed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Swept {
    pub entries: usize,
    pub bytes: u64,
}

#[cfg(test)]
mod tests;
