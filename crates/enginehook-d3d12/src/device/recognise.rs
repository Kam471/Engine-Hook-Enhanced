//! Which card this process runs on, found once at its start.
//!
//! [`recognise`] takes the adapter the device will be made on, by the same choice
//! ([`super::select_adapter`]), and settles the column of facts for it
//! ([`crate::gpu_build`]). The launcher, the preparation, the prewarm and the
//! game each call it first: threads are made, stores are named and programs are
//! translated by those facts long before a device is there. No device is made
//! here.
//!
//! An AMD card has two columns. Under Wine it is the plain one: Mesa's driver
//! has no AGS, and the library is not even loaded. On Windows AMD's own library
//! is asked (`agsInitialize`): where it says that the driver has no AGS, the
//! card runs on plain D3D12 and the start line says so with the library's code.
//! That is a fact found before the choice, not a second attempt: every other
//! answer stops by name, and a device that AGS does not make is the stop
//! `ags-device-create-failed`.
//!
//! [`super::open`] asks again and refuses another adapter than the settled one.

use std::sync::{Mutex, PoisonError};

use super::{AdapterInfo, AdapterRequest};
use crate::ags;
use crate::error::{Error, Result, Step};
use crate::gpu_build::{self, AMD_AGS, AMD_PLAIN, AMD_VENDOR, Card, INTEL, NVIDIA};

/// A device was asked for on another card than the one this process settled on.
pub const OTHER_CARD: &str = "device-not-the-settled-card";
/// No column is written for the card's maker.
pub const NOT_SUPPORTED: &str = "card-not-supported";
/// Intel's column is there, but only a build with the feature `intel` runs on it.
pub const INTEL_NOT_SUPPORTED: &str = "intel-not-supported";

/// The answers of `agsInitialize` that say the driver has no AGS: one older than
/// it (`AGS_LEGACY_DRIVER`), and none of AMD's (`AGS_NO_AMD_DRIVER_INSTALLED`).
const NO_AGS: [i32; 2] = [5, 6];

/// The LUID and the maker of the adapter this process settled on. Both: a tool
/// in the process can change the maker DXGI names and leave the LUID, and the
/// translator is told the maker again at the device open.
static SETTLED: Mutex<Option<(u64, u32)>> = Mutex::new(None);

/// Whether `adapter` is the settled one, still with the maker it had then.
fn is_settled((luid, vendor): (u64, u32), adapter: &AdapterInfo) -> bool {
    (luid, vendor) == (adapter.luid, adapter.vendor)
}

/// Settles the facts of the card a device for `request` will be made on; the
/// first call decides, the later ones find it done. The software adapter has no
/// column: a test names one.
pub fn recognise(request: AdapterRequest) -> Result<()> {
    if request == AdapterRequest::Software || SETTLED.lock().unwrap_or_else(PoisonError::into_inner).is_some() {
        return Ok(());
    }
    #[cfg(any(test, feature = "test-vendor-ags"))]
    enginehook_contract::test_card::before_hardware("device::recognise");
    let (adapter, info) = super::select_adapter(&super::open_factory()?, request)?;
    super::start::adapter(&adapter, &info.name);
    on(&info)
}

/// The memory Windows calls the card's own (`DedicatedVideoMemory`), in bytes, of
/// the adapter a device for `request` will be made on; no device is made.
pub fn own_memory(request: AdapterRequest) -> Result<u64> {
    #[cfg(any(test, feature = "test-vendor-ags"))]
    if request != AdapterRequest::Software {
        enginehook_contract::test_card::before_hardware("device::own_memory");
    }
    Ok(super::select_adapter(&super::open_factory()?, request)?.1.dedicated_video_memory)
}

/// Settles on `adapter`, or checks that it is the settled one.
pub(super) fn on(adapter: &AdapterInfo) -> Result<()> {
    let refuse = |shape| Error::Unsupported { step: Step::AdapterSelection, shape };
    if adapter.software {
        return Ok(());
    }
    let mut settled = SETTLED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(card) = *settled {
        return if is_settled(card, adapter) { Ok(()) } else { Err(refuse(OTHER_CARD)) };
    }
    let (card, code) = column(adapter.vendor, crate::wine::running(), super::ags::ready).map_err(refuse)?;
    if !gpu_build::settle(card) {
        return Err(refuse(OTHER_CARD));
    }
    *settled = Some((adapter.luid, adapter.vendor));
    enginehook_contract::sink::add_start_fact("flavour", card.name);
    if let Some(code) = code {
        enginehook_contract::sink::add_start_fact("ags", format!("none code={code}"));
    }
    tracing::info!(ags_code = code, "the card is recognised: {}", card.name);
    Ok(())
}

/// The column for a card of `vendor`, and the library's code where that is why
/// an AMD card has none of AGS. `ags` is asked for an AMD card on Windows alone.
fn column(vendor: u32, wine: bool, ags: impl FnOnce() -> std::result::Result<(), ags::Refusal>) -> std::result::Result<(&'static Card, Option<i32>), &'static str> {
    // A build to try the plain column on Windows, never a product.
    if cfg!(feature = "amd-plain") && vendor == AMD_VENDOR {
        return Ok((&AMD_PLAIN, None));
    }
    if vendor == AMD_VENDOR && !wine {
        return match ags() {
            Ok(()) => Ok((&AMD_AGS, None)),
            Err(ags::Refusal::Initialize(code)) if NO_AGS.contains(&code) => Ok((&AMD_PLAIN, Some(code))),
            Err(refusal) => {
                match refusal {
                    ags::Refusal::Initialize(_) => {
                        tracing::error!(?refusal, "AGS did not start: install the newest AMD driver, or this one again (its version is in the start line)");
                    }
                    _ => tracing::error!(?refusal, "{} beside the program is missing or not this program's: unpack the whole package again", ags::LIBRARY),
                }
                Err(refusal.name())
            }
        };
    }
    match vendor {
        AMD_VENDOR => Ok((&AMD_PLAIN, None)),
        _ if vendor == NVIDIA.vendor => Ok((&NVIDIA, None)),
        _ if vendor == INTEL.vendor && cfg!(feature = "intel") => Ok((&INTEL, None)),
        _ if vendor == INTEL.vendor => Err(INTEL_NOT_SUPPORTED),
        _ => Err(NOT_SUPPORTED),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ags::Refusal;

    fn never() -> std::result::Result<(), Refusal> {
        panic!("AGS is asked for an AMD card on Windows alone")
    }

    #[test]
    fn every_maker_gets_its_column_or_a_stop_with_a_name() {
        let of = |vendor, wine| column(vendor, wine, never).map(|(card, code)| (card.name, code));
        for wine in [false, true] {
            assert_eq!(of(0x10de, wine), Ok((NVIDIA.name, None)));
            let intel = if cfg!(feature = "intel") { Ok((INTEL.name, None)) } else { Err("intel-not-supported") };
            assert_eq!(of(0x8086, wine), intel);
            for other in [0, 0x1414, 0x5143] {
                assert_eq!(of(other, wine), Err("card-not-supported"));
            }
        }
        assert_eq!(of(0x1002, true), Ok((AMD_PLAIN.name, None)), "Wine has no AGS: the library is not loaded");
    }

    #[test]
    #[cfg(not(feature = "amd-plain"))]
    fn an_amd_card_runs_without_ags_only_when_the_library_says_there_is_none() {
        let of = |answer| column(0x1002, false, || answer).map(|(card, code)| (card.name, code));
        assert_eq!(of(Ok(())), Ok((AMD_AGS.name, None)));
        for code in 1..=11 {
            let want = if matches!(code, 5 | 6) { Ok((AMD_PLAIN.name, Some(code))) } else { Err("ags-initialize-failed") };
            assert_eq!(of(Err(Refusal::Initialize(code))), want, "{code}");
        }
        assert_eq!(of(Err(Refusal::Library)), Err("ags-library-missing"));
        assert_eq!(of(Err(Refusal::Export)), Err("ags-library-export"));
    }

    #[test]
    fn another_adapter_or_another_maker_is_not_the_settled_card() {
        let card = |luid, vendor| AdapterInfo { luid, name: String::new(), dedicated_video_memory: 0, software: false, vendor };
        assert!(is_settled((7, 0x1002), &card(7, 0x1002)));
        assert!(!is_settled((7, 0x1002), &card(8, 0x1002)));
        assert!(!is_settled((7, 0x1002), &card(7, 0x10de)), "the maker was changed on the way");
    }

    #[test]
    fn the_software_adapter_settles_nothing() {
        let software = AdapterInfo { luid: 1, name: String::new(), dedicated_video_memory: 0, software: true, vendor: 0x1414 };
        assert!(on(&software).is_ok() && recognise(AdapterRequest::Software).is_ok());
        assert!(SETTLED.lock().unwrap().is_none());
    }
}
