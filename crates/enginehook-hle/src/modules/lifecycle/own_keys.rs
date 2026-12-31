//! The program's own keys in the title's window: which one a key message is
//! ([`shortcuts`]), what it does, and that the title gets nothing of it. The
//! open menu's keys go the same way.

use std::sync::atomic::{AtomicBool, Ordering};

use enginehook_keys::bindings::{ALT_ENTER, Action};
use enginehook_keys::controls::key_of_message;
use enginehook_settings::hub::{self, shortcuts};
use windows_sys::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_CONTROL, VK_F4, VK_RETURN, VK_SHIFT};
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

use super::{menu_input, window_mode};
use crate::modules::gameinput;

/// The last key down was one of ours: the letters Windows made of it are none
/// of the title's either.
static LETTERS_ARE_OURS: AtomicBool = AtomicBool::new(false);

/// The key of a key message as the bindings name it. With Alt held Enter is a
/// key of its own, and F4 is Windows'.
pub(super) fn key_of(wparam: WPARAM, lparam: LPARAM) -> Option<u8> {
    let alt = lparam & (1 << 29) != 0;
    match u16::try_from(wparam).ok()? {
        VK_RETURN if alt => Some(ALT_ENTER),
        VK_F4 if alt => None,
        key => key_of_message(key, lparam),
    }
}

/// Takes the message of a key that is ours. `false`: it goes on.
pub(super) fn take(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> bool {
    let down = match message {
        wm::WM_KEYDOWN | wm::WM_SYSKEYDOWN => true,
        wm::WM_KEYUP | wm::WM_SYSKEYUP => false,
        wm::WM_CHAR | wm::WM_DEADCHAR | wm::WM_SYSCHAR | wm::WM_SYSDEADCHAR => return LETTERS_ARE_OURS.load(Ordering::Relaxed),
        _ => return false,
    };
    let key = key_of(wparam, lparam);
    if key.is_some_and(window_mode::wanted_by_the_mods) && window_mode::of_the_mods(unsafe { GetKeyState(i32::from(VK_CONTROL)) } < 0) {
        if down {
            LETTERS_ARE_OURS.store(false, Ordering::Relaxed);
        }
        return false;
    }
    let ours = key.and_then(shortcuts::pressed);
    if down {
        LETTERS_ARE_OURS.store(ours.is_some(), Ordering::Relaxed);
    }
    let first = down && lparam & (1 << 30) == 0;
    // F7, F8 and the like have no sense in the open menu.
    let in_play = first && !hub::menu_open();
    match ours {
        Some(Action::FullScreen) => {
            if first && unsafe { wm::GetParent(hwnd) }.is_null() {
                window_mode::toggle(hwnd);
            }
            true
        }
        Some(Action::ReleaseMouse) => {
            if in_play {
                gameinput::toggle_user_mouse_capture(hwnd);
            }
            true
        }
        Some(action @ (Action::VehicleCamera | Action::MouseSlower | Action::MouseFaster)) => {
            if in_play && gameinput::native_mouse_enabled() {
                match action {
                    Action::VehicleCamera => {
                        crate::mousehook::next_vehicle_auto_center();
                    }
                    slower_or_faster => {
                        let step = if slower_or_faster == Action::MouseSlower { 1.0 / 1.15 } else { 1.15 };
                        gameinput::adjust_mouse_sensitivity(step);
                    }
                }
            }
            true
        }
        // The hub's: the menu, the performance display, the frame log and the
        // keys that steer the open menu.
        _ => {
            let shift = unsafe { GetKeyState(i32::from(VK_SHIFT)) } < 0;
            let taken = down && hub::key(key.map_or(0, u32::from), shift, !first);
            if taken {
                menu_input::follow(hwnd);
            }
            taken || ours.is_some()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALT: LPARAM = 1 << 29;

    #[test]
    fn alt_enter_is_a_key_of_its_own_and_alt_f4_stays_windows() {
        let enter = usize::from(VK_RETURN);
        assert_eq!((key_of(enter, ALT), key_of(enter, 0)), (Some(ALT_ENTER), Some(0x0D)));
        assert_eq!((key_of(usize::from(VK_F4), ALT), key_of(usize::from(VK_F4), 0)), (None, Some(0x73)));
        assert_eq!(key_of(0x7A, 0x57 << 16), Some(0x7A));
        assert_eq!(key_of(usize::from(b'Q'), 0x1E << 16), Some(b'A'), "a letter by its place: a French keyboard");
        assert_eq!(key_of(0x1_0079, 0), None);
    }

    /// Without a hub and with nothing pressed for real.
    #[test]
    fn our_keys_and_their_letters_are_taken_and_the_others_go_on() {
        let none = std::ptr::null_mut();
        let held = 1 << 30;
        // F8 held, then let go: no first press, so nothing is done.
        for message in [wm::WM_KEYDOWN, wm::WM_KEYUP] {
            assert!(take(none, message, 0x77, held));
        }
        assert!(take(none, wm::WM_KEYDOWN, 0xDB, held));
        assert!(take(none, wm::WM_CHAR, usize::from(b'['), held), "the letter of that key");
        assert!(take(none, wm::WM_SYSKEYDOWN, usize::from(VK_RETURN), ALT | held));
        assert!(take(none, wm::WM_SYSCHAR, 0x0D, ALT));
        for message in [wm::WM_KEYDOWN, wm::WM_KEYUP, wm::WM_CHAR] {
            assert!(!take(none, message, usize::from(b'W'), 0x11 << 16));
        }
        assert!(!take(none, wm::WM_KEYDOWN, usize::from(VK_RETURN), held));
        assert!(!take(none, wm::WM_MOUSEMOVE, 0x77, 0));
    }
}
