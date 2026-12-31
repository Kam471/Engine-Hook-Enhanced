//! The units both stores still hold in GDeflate, packed again in blocks, each under its
//! own key in the same store. It reads
//! the stores alone, no file of the game, and play serves both kinds: it may stop at any
//! moment, and goes on where it was. The generic part is
//! [`enginehook_cache::AssetStore::rewrite`].

use std::path::Path;
use std::sync::atomic::AtomicBool;

use enginehook_cache::blocks::{Order, encode_kept};
use enginehook_cache::{AssetStore, Codec, Identity, Opening, Place, Rewrite, Rewritten, Tally, adopted_dir};
use enginehook_contract::refusal::Refusal;

use super::piece_store::{convert, pieces};
use super::texture_store::{stamp, stored};

pub use enginehook_cache::REWRITE_STOPPED as STOPPED;

/// A unit that equals its checksum does not unpack: no damage of the disk but a fault of
/// the program that packed it, or of the codec. The unit stays, and the pass ends.
pub const NOT_UNPACKED: Refusal = Refusal::new("stored-repack-unit-not-unpacked");

/// What a store's units become, in percent of their stored bytes: above what the largest
/// samples gave (111 and 115.5).
const TEXTURES_BECOME: u64 = 115;
const WORLD_BECOMES: u64 = 120;

/// What there is to pack again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Left {
    pub textures: Tally,
    pub world: Tally,
}

impl Left {
    /// Unpacked bytes: what the time goes with.
    pub fn raw(&self) -> u64 {
        self.textures.raw + self.world.raw
    }

    /// Free bytes the drive needs before it starts. The world's comes after the textures.
    pub fn needs(&self) -> u64 {
        self.textures.needs(TEXTURES_BECOME).max(self.textures.grows(TEXTURES_BECOME) + self.world.needs(WORLD_BECOMES))
    }

    /// Bytes both stores are larger by in the end.
    pub fn grows(&self) -> u64 {
        self.textures.grows(TEXTURES_BECOME) + self.world.grows(WORLD_BECOMES)
    }

    pub fn is_empty(&self) -> bool {
        self.textures.entries + self.world.entries == 0
    }
}

/// What the stores under `cache_root` have left, those this version takes over at its
/// next start too. Changes nothing.
pub fn left(cache_root: &Path) -> Result<Left, Refusal> {
    let of = |kind: &str, identity: Identity, adopts: fn(&Identity) -> bool, packed: u8| {
        let dir = adopted_dir(cache_root, kind, &identity, &|_, have| adopts(have))?;
        AssetStore::tally(&dir, &|kind| kind == packed)
    };
    Ok(Left {
        textures: of(stamp::STORE_KIND, stored::identity(), stored::adopts, stored::KIND_TEXTURE_MIPS)?,
        world: of(pieces::STORE_KIND, pieces::identity(), pieces::adopts, pieces::KIND_GDEFLATE)?,
    })
}

/// How a pass over both stores goes.
pub struct How<'a> {
    pub threads: usize,
    /// GDeflate, one for each thread.
    pub codec: &'a (dyn Fn() -> Result<Box<dyn Codec>, Refusal> + Sync),
    pub stop: &'a AtomicBool,
    /// Unpacked bytes done and of all to do, over both stores.
    pub progress: &'a (dyn Fn(u64, u64) + Sync),
    /// The check of a store (its name first) whose last writing session did not end.
    pub opening: &'a dyn Fn(&str, Opening),
}

/// What a pass did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Repacked {
    pub textures: Rewritten,
    pub world: Rewritten,
    /// Bytes free and needed, when they were too few to begin.
    pub no_room: Option<(u64, u64)>,
    /// Why it ended before the last unit. Both stores are whole all the same.
    pub ended: Option<Refusal>,
}

/// Packs again what is [`left`] in both stores. `Err`: a store could not be opened, or
/// not be finished again.
pub fn repack(cache_root: &Path, how: &How<'_>) -> Result<Repacked, Refusal> {
    stored::adopt_earlier(cache_root)?;
    convert::adopt_earlier(cache_root)?;
    let left = left(cache_root)?;
    let mut done = Repacked::default();
    if left.is_empty() {
        return Ok(done);
    }
    let (free, needs) = (enginehook_cache::free_space(cache_root)?, left.needs());
    if free < needs {
        (done.no_room, done.ended) = (Some((free, needs)), Some(enginehook_cache::CACHE_DISK_FULL));
        return Ok(done);
    }
    let total = left.raw();
    let order = |kind| if kind == stored::KIND_TEXTURE_MIPS_BLOCKS { Order::Halves8 } else { Order::Bytes16 };
    let one = |store: &str, identity: &Identity, tally: &Tally, (from, to): (u8, u8), percent, behind: u64, distrust: &(dyn Fn() -> Result<(), Refusal> + Sync)| {
        if tally.entries == 0 {
            return Ok(Rewritten::default());
        }
        let turn = || {
            let codec = (how.codec)()?;
            let (mut raw, mut back) = (Vec::new(), Vec::new());
            Ok(move |unit: Place, packed: &[u8]| {
                raw.clear();
                if let Err(refusal) = codec.decompress_cpu(packed, unit.raw_len as usize, &mut raw) {
                    tracing::error!(refusal = refusal.name(), offset = unit.offset, stored = unit.stored_len, raw = unit.raw_len, "packing again: a unit that equals its checksum does not unpack");
                    return Err(NOT_UNPACKED);
                }
                Ok((to, encode_kept(&raw, order(to), &mut back)?))
            })
        };
        let rewrite = Rewrite {
            wanted: &|kind| kind == from,
            percent,
            threads: how.threads,
            stop: how.stop,
            progress: &|now, _| (how.progress)(behind + now, total),
            worker: &enginehook_d3d12::workers::below_normal,
            damaged: distrust,
        };
        AssetStore::rewrite(cache_root, store, identity, &rewrite, turn, &|e| (how.opening)(store, e))
    };
    let kinds = (stored::KIND_TEXTURE_MIPS, stored::KIND_TEXTURE_MIPS_BLOCKS);
    done.textures = one(stamp::STORE_KIND, &stored::identity(), &left.textures, kinds, TEXTURES_BECOME, 0, &|| stamp::distrust(cache_root))?;
    if done.textures.ended.is_none() {
        let distrust = || convert::distrust(cache_root);
        if left.world.entries != 0 && !left.world.stamped {
            // An earlier program wrote it last: the stamp beside it may be of another rule
            // (`convert::spared`), and the pass's own manifest would no longer say so.
            distrust()?;
        }
        let kinds = (pieces::KIND_GDEFLATE, pieces::KIND_GPU_BLOCKS);
        done.world = one(pieces::STORE_KIND, &pieces::identity(), &left.world, kinds, WORLD_BECOMES, left.textures.raw, &distrust)?;
    }
    done.no_room = done.textures.no_room.or(done.world.no_room);
    done.ended = done.textures.ended.or(done.world.ended);
    Ok(done)
}

#[cfg(test)]
mod tests;
