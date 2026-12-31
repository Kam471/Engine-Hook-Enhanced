//! What a run asks of DirectStorage, and where a unit's load reads: the store,
//! always, in the product. Who unpacks a unit is a fact of its stored kind,
//! not of this file.

use enginehook_contract::plan::{Load, StoredCodec};
use enginehook_d3d12::storage::Options;

#[cfg(feature = "telemetry")]
pub use super::blocks_trial::{open as open_trial, taken};

/// The store a unit is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    Textures,
    World,
}

/// The mark of `load` in the reload trace: 1 when our threads unpack it.
pub fn mark(load: &Load) -> u8 {
    u8::from(load.codec != StoredCodec::GDeflate)
}

/// The product's way, unless a run of the measuring build holds
/// `storage-metacommand` off.
pub fn options() -> Options {
    Options { no_metacommand: !enginehook_telemetry::ab_on!("storage-metacommand", true), ..Options::default() }
}

/// The trial's stores; only the measuring build has one.
#[cfg(not(feature = "telemetry"))]
pub fn open_trial(_assets: &std::path::Path) -> Result<(), enginehook_contract::refusal::Refusal> {
    Ok(())
}

/// `load` as it is: only the measuring build has a trial that changes it.
#[cfg(not(feature = "telemetry"))]
#[inline(always)]
pub fn taken(load: Load, _of: Of, _key: enginehook_cache::Key, _owner: &crate::device::DeviceOwner) -> Result<Load, enginehook_contract::refusal::Refusal> {
    Ok(load)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_without_a_trial_is_the_product() {
        assert_eq!(options(), Options::default());
    }
}
