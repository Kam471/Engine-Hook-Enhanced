//! Seams `create/dstorage-factory` and `content/dstorage-read`: everything the
//! title reads through DirectStorage.
//!
//! - [`title`]: the title's own DirectStorage objects and the hooks;
//! - [`partial_reads`]: file reads that end inside a packed piece;
//! - [`textures`]: streamed textures, from the store to video memory;
//! - [`texture_store`]: the converted textures on disk;
//! - [`piece_store`]: the other converted pieces on disk, geometry first;
//! - [`retention`]: content the title let go of, kept for its next ask;
//! - [`repack`]: the units of both stores in the older packing, packed again in place;
//! - [`originals`]: the list of the game's files both stores convert;
//! - [`rest`]: what no store has of an original, kept beside them;
//! - [`taken_out`]: a file of the game that is not there any more, opened and read from
//!   its rest;
//! - [`settle`]: whose a store's data is, when nothing in its folder says it;
//! - [`paths`]: the title's drives.

pub mod originals;
#[cfg(feature = "telemetry")]
pub mod blocks_trial;
pub mod partial_reads;
mod paths;
pub mod on_demand;
pub mod piece_store;
pub mod repack;
pub mod rest;
pub(crate) mod retention;
mod road;
pub mod settle;
pub mod taken_out;
pub mod texture_store;
pub mod textures;
pub mod title;

use enginehook_contract::refusal::{Field, Refusal, Value, stop_with};
use enginehook_telemetry::count;

pub use paths::{PathResolver, set_path_resolver, title_root};
pub use title::{audit, install, install_table};

/// Seam of the factory call.
pub const SEAM_FACTORY: &str = "create/dstorage-factory";
/// Seam of the read calls.
pub const SEAM_READ: &str = "content/dstorage-read";

enginehook_telemetry::counters! {
    pub REFUSED = "dstorage/refused";
}

/// Counts and stops: the request is refused, the product stops by name,
/// with `fields` and the title frames above the call (the log alone names
/// the shape and the caller). Cold: the failure path only.
#[cold]
#[inline(never)]
#[track_caller]
pub(super) fn refuse_with(seam: &'static str, refusal: Refusal, fields: &[Field<'_>]) -> ! {
    count!(REFUSED);
    let frames = enginehook_seam::stack::title_chain_here(10);
    let mut all = Vec::with_capacity(fields.len() + 1);
    all.extend_from_slice(fields);
    all.push(("title_frames", Value::Show(&frames)));
    stop_with(seam, refusal, &all)
}
