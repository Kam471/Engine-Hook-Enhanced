//! A run under another upscaler loads nothing of FSR 4 until the menu opens; the
//! card is then asked, and the DLLs go again. A program of its own, because other
//! tests keep the DLLs loaded and share the settings. The software device stands
//! in for a card without FSR 4.
#![cfg(windows)]

use std::path::Path;
use std::time::{Duration, Instant};

use enginehook_adapter::title_settings::overlay;
use enginehook_d3d12::device::{AdapterRequest, DeviceRequirements, open};
use enginehook_d3d12::upscale::ffx::{LOADER_DLL, UPSCALER_DLL};
use enginehook_settings::input::vk;
use enginehook_settings::{file, hub};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::core::HSTRING;

/// Which of the two DLLs are in this process.
fn loaded() -> [bool; 2] {
    // SAFETY: a name; the module is not used.
    [LOADER_DLL, UPSCALER_DLL].map(|name| unsafe { GetModuleHandleW(&HSTRING::from(name)) }.is_ok())
}

/// Whether the question's answer reached the menu within `limit`.
fn answered(limit: Duration) -> bool {
    let begun = Instant::now();
    while hub::offers_fsr4() {
        if begun.elapsed() > limit {
            return false;
        }
        assert_eq!(hub::settings().upscaler.key(), "rockstar");
        std::thread::sleep(Duration::from_millis(5));
    }
    true
}

#[test]
fn nothing_of_fsr4_is_loaded_until_the_menu_opens() {
    let device =
        open(AdapterRequest::Software, DeviceRequirements::NATIVE).expect("the software device");
    let dlls = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../vendor/fidelityfx-sdk-2.4.0/Kits/FidelityFX/signedbin");
    let folder = tempfile::tempdir().expect("a folder");
    let text = format!(
        "upscaler = rockstar\nfsr4_dll_dir = \"{}\"\n",
        dlls.display()
    );
    std::fs::write(folder.path().join(file::FILE_NAME), text).expect("the settings");
    assert_eq!(overlay::load(folder.path()).upscaler.key(), "rockstar");

    // The start, and the keys of a run that never opens the menu.
    overlay::first_start(&device).expect("nothing is open");
    overlay::saved_model(&device).expect("no FSR 4 is saved");
    overlay::card_limits(&device);
    for code in [vk::F9, vk::RIGHT, vk::TAB] {
        hub::key(code, false, false);
    }
    assert!(
        !answered(Duration::from_millis(500)),
        "asked without the menu"
    );
    assert_eq!(loaded(), [false; 2], "before the menu");

    assert!(hub::key(vk::F10, false, false));
    assert!(answered(Duration::from_secs(60)), "the menu asks");
    assert_eq!(loaded(), [false; 2], "after the answer");
}
