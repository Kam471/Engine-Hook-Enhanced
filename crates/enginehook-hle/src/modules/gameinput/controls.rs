use super::*;

#[cfg(windows)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Controls {
    Auto,
    Keyboard,
    Gamepad,
    DualSense,
}

#[cfg(windows)]
pub(in super::super) fn controls() -> Controls {
    static MODE: LazyLock<Controls> =
        LazyLock::new(|| match std::env::var("ENGINEHOOK_CONTROLS").as_deref() {
            Ok("keyboard") => Controls::Keyboard,
            Ok("gamepad") => Controls::Gamepad,
            Ok("dualsense") => Controls::DualSense,
            _ => Controls::Auto,
        });
    *MODE
}

#[cfg(windows)]
pub(crate) fn pads_only() -> bool {
    // A code mod that owns keyboard and mouse still reads the host's keys and
    // its pads through this GameInput: it gets them as they are, not as the
    // pads-only stand-in. Its own keyboard and mouse stand down through
    // `mnk_on` and `typed_keys` instead.
    !cfg!(test) && !super::code_mod_owns_input() && pads_only_for(controls(), mnk_on())
}

#[cfg(windows)]
pub(super) fn pads_only_for(controls: Controls, mnk: bool) -> bool {
    match controls {
        Controls::Gamepad | Controls::DualSense => true,
        Controls::Keyboard => false,
        Controls::Auto => !mnk,
    }
}

/// Whether the player's own bindings are read ([`typed_pad`]).
#[cfg(windows)]
pub(super) fn typed_keys() -> bool {
    !super::code_mod_owns_input() && !pads_only_for(controls(), mnk_on())
}
#[cfg(not(windows))]
pub(super) fn typed_keys() -> bool {
    false
}

/// Keyboard and mouse are on unless the player turned them off.
#[cfg(windows)]
pub(super) fn mnk_on() -> bool {
    static ON: LazyLock<bool> =
        LazyLock::new(|| std::env::var_os("ENGINEHOOK_MNK").is_none_or(|v| v != "0"));
    if super::code_mod_owns_input() {
        return false;
    }
    *ON
}
#[cfg(not(windows))]
pub(crate) fn pads_only() -> bool {
    false
}

#[cfg(windows)]
pub fn key_prompts() -> bool {
    typed_keys()
}
#[cfg(not(windows))]
pub fn key_prompts() -> bool {
    false
}

#[cfg(windows)]
pub fn printed_letters() -> [u8; 26] {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyboardLayout, MAPVK_VSC_TO_VK, MapVirtualKeyExW,
    };
    let layout = unsafe { GetKeyboardLayout(0) };
    std::array::from_fn(|i| {
        letter_in_layout(b'A' + i as u8, |scan| unsafe {
            MapVirtualKeyExW(scan, MAPVK_VSC_TO_VK, layout)
        })
    })
}
#[cfg(not(windows))]
pub fn printed_letters() -> [u8; 26] {
    std::array::from_fn(|i| b'A' + i as u8)
}

#[cfg(windows)]
pub(super) fn host() -> Box<dyn Source> {
    Box::new(host::Host::default())
}

#[cfg(not(windows))]
pub(super) fn host() -> Box<dyn Source> {
    struct Nothing;
    impl Source for Nothing {
        fn pad(&mut self, _: usize) -> Option<PadState> {
            None
        }
        fn keys(&mut self, _: &mut Vec<KeyState>) {}
        fn rumble(&mut self, _: usize, _: Motors) {}
    }
    Box::new(Nothing)
}
