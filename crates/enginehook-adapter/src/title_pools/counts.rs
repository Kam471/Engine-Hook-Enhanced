//! The makers' question for a pool's configured count, answered with at least
//! the row's. The title asks each once, while it starts.

use std::sync::OnceLock;

use enginehook_contract::refusal::{Value, stop_with};

use super::plan::Places;
use super::{Pool, SEAM, TOO_MANY};

/// The title's lookup: its table, the table's length, the name's hash and the
/// answer for a name it does not have.
type Lookup = extern "system" fn(usize, u32, u32, u32) -> u32;

static FACTS: [OnceLock<(usize, Places)>; Pool::ALL.len()] = [const { OnceLock::new() }; Pool::ALL.len()];

/// `lookup` is the address of the title's function in the verified image.
pub(super) fn set_facts(pool: Pool, lookup: usize, places: Places) {
    let _ = FACTS[pool as usize].set((lookup, places));
}

/// The function that stands in for the lookup at the maker of `pool`.
pub(super) fn hook(pool: Pool) -> Lookup {
    match pool {
        Pool::VehiclePoints => vehicle_points,
        Pool::LoadedTextures => loaded_textures,
    }
}

extern "system" fn vehicle_points(table: usize, buckets: u32, name: u32, default: u32) -> u32 {
    places(Pool::VehiclePoints, table, buckets, name, default)
}

extern "system" fn loaded_textures(table: usize, buckets: u32, name: u32, default: u32) -> u32 {
    places(Pool::LoadedTextures, table, buckets, name, default)
}

fn places(pool: Pool, table: usize, buckets: u32, name: u32, default: u32) -> u32 {
    let Some((lookup, limits)) = FACTS[pool as usize].get() else { stop_with(SEAM, super::BAD_ROW, &[("pool", Value::Name(pool.key()))]) };
    // SAFETY: the function the verified call named, with the title's own
    // arguments.
    let configured = unsafe { std::mem::transmute::<usize, Lookup>(*lookup) }(table, buckets, name, default);
    let Some(places) = limits.of(configured) else {
        stop_with(
            SEAM,
            TOO_MANY,
            &[
                ("pool", Value::Name(pool.key())),
                ("configured", Value::U(u64::from(configured))),
                ("most", Value::U(u64::from(limits.most))),
            ],
        )
    };
    tracing::info!("{}", text(pool, configured, places));
    places
}

pub(super) fn text(pool: Pool, configured: u32, places: u32) -> String {
    format!("title-pools: {} {places} places (configured {configured})", pool.text())
}
