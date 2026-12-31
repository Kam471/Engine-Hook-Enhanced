//! A question at the launcher's start where Windows' Developer Mode is off.
//!
//! Only with it on does Windows let a program tell the driver to make no
//! pipelines anew beside it (`enginehook_d3d12::streamline`, `leaves_programs`),
//! which NVIDIA's does for minutes behind every start. A yes opens Windows' own
//! page for it and changes nothing: the player switches it there, or does not.
//! Asked once, noted in the file [`ASKED`] of the data folder; not at the very
//! first start, which leads through the game's folder.

use std::path::Path;

use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{IDYES, MB_ICONQUESTION, MB_SETFOREGROUND, MB_YESNO, MessageBoxW, SW_SHOWNORMAL};
use windows_sys::core::{PCWSTR, w};

const ASKED: &str = "developer-mode-asked.txt";
const TITLE: PCWSTR = w!("Engine Hook Enhanced");
const QUESTION: PCWSTR = w!(
    "Windows Developer Mode is off on this PC.\n\n\
     You need it to force the D3D background threads off. They can take up to 1/4 of your CPU. \
     With them off, that CPU time is free for more FPS.\n\n\
     Good to know:\n\
     - You can play without it.\n\
     - It is a Windows setting for the whole PC. It also lets Windows install apps from outside the Microsoft Store.\n\
     - If your FPS gets worse, just turn it off again.\n\n\
     Open the Windows setting now? You turn it on there yourself, then start the game.\n\n\
     This is asked only once."
);

/// Asks, if there is something to ask. Before the launcher's window is there.
pub(crate) fn at_the_launcher(config: &enginehook_host::Config) {
    let data = &config.data_dir;
    // Without NVIDIA's driver there is nothing to better.
    if cfg!(test) || !crate::moved::settings_file(config).is_file() || enginehook_d3d12::shader_heap::read().is_err() {
        return;
    }
    offer(on(), data, || {
        // SAFETY: terminated texts of the program's own; no window owns the box.
        unsafe {
            if MessageBoxW(std::ptr::null_mut(), QUESTION, TITLE, MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND) == IDYES {
                ShellExecuteW(std::ptr::null_mut(), w!("open"), w!("ms-settings:developers"), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL);
            }
        }
    });
}

fn offer(on: bool, data: &Path, ask: impl FnOnce()) {
    let asked = data.join(ASKED);
    if on || asked.exists() || !for_this_card() {
        return;
    }
    // First the note: where it cannot be written, every start would ask.
    let text = "The launcher asked about Windows' Developer Mode. Delete this file, and it asks once more.\r\n";
    if std::fs::write(asked, text).is_ok() {
        ask();
    }
}

/// Whether the card is NVIDIA's; looked at only where there is something to ask.
fn for_this_card() -> bool {
    cfg!(test) || enginehook_adapter::device::recognise().is_ok() && enginehook_d3d12::gpu_build::is_nvidia()
}

/// Whether Developer Mode is on. Windows has no value where it never was.
fn on() -> bool {
    let (mut value, mut size) = (0u32, 4u32);
    // SAFETY: terminated names; a value of four bytes and its size.
    let answer = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\AppModelUnlock"),
            w!("AllowDevelopmentWithoutDevLicense"),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            std::ptr::addr_of_mut!(value).cast(),
            &mut size,
        )
    };
    answer == 0 && value != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_asks_once_and_only_where_it_is_off() {
        let data = tempfile::tempdir().unwrap();
        offer(true, data.path(), || unreachable!("it is on"));
        assert!(!data.path().join(ASKED).exists(), "switched off later, it asks");
        let mut asked = 0;
        for _ in 0..3 {
            offer(false, data.path(), || asked += 1);
        }
        assert_eq!(asked, 1);
        offer(false, &data.path().join("not there"), || unreachable!("every start would ask"));
    }
}
