//! A card without FSR 4, stood in for by the software device: the shipped DLLs
//! are loaded only to ask, refuse by name and are unloaded again. A program of
//! its own, because other tests keep them loaded.
#![cfg(windows)]

use std::path::Path;

use enginehook_contract::test_card;
use enginehook_d3d12::upscale::ffx::{CreatePlan, LOADER_DLL, PROVIDER_NOT_4, Sdk, UPSCALER_DLL};
use enginehook_d3d12::upscale::model::{CARD_UNSUPPORTED, Model, Offer, apply, offer};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::core::HSTRING;

/// Which of the two DLLs are in this process.
fn loaded() -> [bool; 2] {
    // SAFETY: a name; the module is not used.
    [LOADER_DLL, UPSCALER_DLL].map(|name| unsafe { GetModuleHandleW(&HSTRING::from(name)) }.is_ok())
}

#[test]
fn nothing_of_the_shipped_upscaler_stays_on_a_card_without_fsr4() {
    let device = test_card::warp().device();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor/fidelityfx-sdk-2.4.0/Kits/FidelityFX/signedbin");
    assert_eq!(loaded(), [false; 2]);
    for keep in [false, true] {
        assert_eq!(offer(&dir, &device, keep), Ok(Offer::Nothing));
        assert_eq!(loaded(), [false; 2], "after the question, {keep}");
    }

    let sdk = Sdk::load(&dir).expect("the vendored DLLs load");
    assert_eq!(loaded(), [true; 2]);
    for model in [Model::Auto, Model::Int8, Model::Int8Lite] {
        assert_eq!(
            apply(&sdk, model, &device),
            Err(CARD_UNSUPPORTED),
            "{model:?}"
        );
    }
    // What the refusal foretells: the SDK's own create gives this device none.
    let plan = CreatePlan {
        flags: 1 | 8,
        max_render: (1706, 960),
        max_upscale: (2560, 1440),
        version: 0x0100_1001,
    };
    assert_eq!(sdk.create(&device, &plan).err(), Some((PROVIDER_NOT_4, 0)));
    // SAFETY: the create destroyed its context again.
    unsafe { sdk.unload() };
    assert_eq!(loaded(), [false; 2], "after the refusal");
}
