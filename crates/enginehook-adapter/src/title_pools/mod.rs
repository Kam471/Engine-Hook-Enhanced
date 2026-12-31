//! Seam `capacity/title-pools`: two pools of the title with a fixed number of
//! places, whose takers break without a word when none is left.
//!
//! - **Larger**: the makers' lookup of the configured count answers at least
//!   the row's count ([`counts`]). Twice at the start, nothing afterwards.
//! - **How full they are**, in every build: once a second the memory watcher
//!   reads the two counts the title keeps ([`marks`]); the minute's line and
//!   every stop have them, with the highest one seen.
//! - **Full**: the takers' `int3` becomes the named stop [`POOL_FULL`].
//!
//! No switch: the table is installed whole or refused.

mod counts;
mod install;
pub mod marks;
pub mod plan;
#[cfg(test)]
mod tests;

use enginehook_contract::refusal::{Refusal, Value, stop_with};

pub use install::{audit, install, install_table};

pub const SEAM: &str = "capacity/title-pools";

pub const BAD_TABLE: Refusal = Refusal::new("title-pools-site-table");
pub const BAD_IMAGE: Refusal = Refusal::new("title-pools-image-mismatch");
pub const BAD_ROW: Refusal = Refusal::new("title-pools-site-row");
pub const BAD_BYTES: Refusal = Refusal::new("title-pools-site-bytes");
pub const PATCH_FAILED: Refusal = Refusal::new("title-pools-patch-failed");
/// A pool has no place left.
pub const POOL_FULL: Refusal = Refusal::new("title-pool-full");

/// The configuration asks for more places than the title can index.
pub const TOO_MANY: Refusal = Refusal::new("title-pool-places-past-limit");

/// The pools, in the order of every array of this seam.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pool {
    /// The places where the loaded map lets vehicles appear.
    VehiclePoints,
    /// The streamed textures something loaded uses.
    LoadedTextures,
}

impl Pool {
    pub const ALL: [Pool; 2] = [Pool::VehiclePoints, Pool::LoadedTextures];

    /// As the site rows name it.
    pub const fn key(self) -> &'static str {
        match self {
            Pool::VehiclePoints => "vehicle-points",
            Pool::LoadedTextures => "loaded-textures",
        }
    }

    /// As the log names it.
    pub const fn text(self) -> &'static str {
        match self {
            Pool::VehiclePoints => "vehicle spawn points",
            Pool::LoadedTextures => "streamed textures in use",
        }
    }
}

/// Reached from a taker's stub with no place left in the pool at `index` of
/// [`Pool::ALL`].
pub extern "system" fn pool_full(index: u32) -> ! {
    let pool = Pool::ALL[index as usize % Pool::ALL.len()];
    let (now, most) = marks::of(pool);
    let frames = enginehook_seam::stack::title_chain_here(10);
    stop_with(
        SEAM,
        POOL_FULL,
        &[
            ("pool", Value::Name(pool.key())),
            ("used", Value::U(now.map_or(0, |count| u64::from(count.used)))),
            ("places", Value::U(now.map_or(0, |count| u64::from(count.places)))),
            ("most", Value::U(u64::from(most))),
            ("title_frames", Value::Show(&frames)),
        ],
    )
}
