//! The program's own keys: what the player's keys file makes of them.

use super::*;

/// The keys file has it now: an older file's line is read there once.
#[test]
fn an_older_files_frame_log_key_is_no_setting_any_more() {
    use enginehook_keys::bindings::Keys;
    for value in ["F12", "off", "F9", ""] {
        assert_eq!(file::parse(&format!("frame_log_key = {value}")), Ok(Settings::default()), "{value:?} stops nothing");
    }
    assert!(!file::render(&Settings::default()).contains("frame_log_key"));
    let dir = std::env::temp_dir().join(format!("eh-record-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(file::FILE_NAME);
    assert_eq!(file::frame_log_key(&path), None, "no file");
    for (line, keys) in [
        ("frame_log_key = F12", Some(Keys::of(&[0x7B]))),
        ("fps_cap = 60\nframe_log_key = f1 # mine", Some(Keys::of(&[0x70]))),
        ("frame_log_key = off", Some(Keys::default())),
        ("frame_log_key = F9", None),
        ("frame_log_key = F6", None),
        ("frame_log_key = G", None),
        ("# frame_log_key = F1", None),
        ("fps_cap = 60", None),
    ] {
        std::fs::write(&path, line).unwrap();
        assert_eq!(file::frame_log_key(&path), keys, "{line}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The defaults again when the test ends, also by a failure.
struct DefaultKeys;

impl Drop for DefaultKeys {
    fn drop(&mut self) {
        hub::shortcuts::use_keys(&Default::default(), std::array::from_fn(|i| b'A' + i as u8));
    }
}

#[test]
fn the_players_own_keys_are_taken_and_the_freed_ones_are_the_titles() {
    use enginehook_keys::bindings::{Action, Bindings};
    static PRESSED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    fn pressed() {
        PRESSED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    let presses = || PRESSED.load(std::sync::atomic::Ordering::Relaxed);
    let use_file = |text: &str| hub::shortcuts::use_keys(&Bindings::parse(text).0, std::array::from_fn(|i| b'A' + i as u8));
    const F5: u8 = 0x74;
    const F12: u8 = 0x7B;
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let _after = DefaultKeys;
    hub::reset_for_test(Settings { perf_overlay: PerfOverlay::Off, ..Settings::default() });
    let press = |key: u8| hub::key(u32::from(key), false, false);
    assert!(!press(F5) && !hub::hides_polled_key(F5), "nobody records yet");
    assert!(hub::on_frame_log_key(pressed) && !hub::on_frame_log_key(pressed), "one taker");
    assert!(press(F5) && hub::hides_polled_key(F5));
    assert!(hub::key(u32::from(F5), false, true), "held: still ours, and one press");
    assert_eq!(presses(), 1);
    assert!(!press(0) && !hub::hides_polled_key(0x75), "F6 is left to Kerosene");

    // The file is saved with other keys, while the game runs.
    use_file("RecordFrames = F12\nPerformanceDisplay = O\nSettingsMenu = Down\n");
    assert!(!press(F5) && !hub::hides_polled_key(F5));
    assert!(press(F12) && hub::hides_polled_key(F12) && presses() == 2);
    assert!(!press(0x78) && !hub::hides_polled_key(0x78), "F9 is the title's now");
    assert!(press(b'O') && hub::settings().perf_overlay == PerfOverlay::Fps);
    assert_eq!(hub::shortcuts::name(Action::PerformanceDisplay).as_deref(), Some("O"));
    // A key that steers the menu opens it, then steers it, and Esc closes.
    assert!(press(0x28) && hub::menu_open());
    assert!(press(0x28) && hub::menu_open());
    assert!(press(b'O') && hub::settings().perf_overlay == PerfOverlay::Compact, "the display's key works over the menu");
    assert!(press(0x1B) && !hub::menu_open());

    use_file("RecordFrames = none\nPerformanceDisplay = none\nSettingsMenu = none\nFullScreen = none\n");
    for key in [F5, F12, 0x78, 0x79, 0x7A, b'O', 0] {
        assert!(!press(key) && !hub::hides_polled_key(key), "{key:#x}");
    }
    assert_eq!((presses(), hub::menu_open(), hub::shortcuts::name(Action::PerformanceDisplay)), (2, false, None));
    hub::reset_for_test(Settings::default());
}

/// The button asks whoever changes the window and changes no setting; the menu
/// then says what the window is, also when a key changed it while it was shut.
#[test]
fn the_window_modes_button_asks_the_window() {
    use crate::menu_view::Shape;
    static ASKED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    fn asked() {
        ASKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    let shows = |words: &str| {
        let mut scene = crate::menu_view::Scene::default();
        hub::scene((1920, 1080), 1.0, &mut scene).expect("an open menu");
        scene.shapes.iter().any(|s| matches!(s, Shape::Text { text, .. } if text == words))
    };
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    hub::reset_for_test(Settings::default());
    assert!(hub::on_window_mode(asked) && !hub::on_window_mode(asked), "one taker");
    hub::window_covers(true);
    // The settings' key, Tab to Display, End, Enter.
    for key in [0x79, 0x09, 0x09, 0x23] {
        assert!(hub::key(key, false, false));
    }
    assert!(shows("Change to a window"));
    let before = hub::settings();
    assert!(hub::key(0x0D, false, false));
    assert_eq!((ASKED.load(std::sync::atomic::Ordering::Relaxed), hub::settings()), (1, before));
    hub::window_covers(false);
    assert!(shows("Change to full screen"));
    hub::reset_for_test(Settings::default());
}

/// The menu names the key in force, and none when there is none.
#[test]
fn the_menu_names_the_performance_displays_key_in_force() {
    use enginehook_keys::bindings::Bindings;
    let _one = HUB_TESTS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let _after = DefaultKeys;
    let mut french: [u8; 26] = std::array::from_fn(|i| b'A' + i as u8);
    french[usize::from(b'W' - b'A')] = b'Z';
    for (file, shown) in [
        ("", "Performance overlay (F9)"),
        ("PerformanceDisplay = W", "Performance overlay (Z)"),
        ("PerformanceDisplay = none", "Performance overlay"),
    ] {
        hub::shortcuts::use_keys(&Bindings::parse(file).0, french);
        assert_eq!(layout::label_with_key(Field::PerfOverlay), shown);
        assert_eq!(layout::label_text(Field::PerfOverlay), "Performance overlay");
        assert_eq!(layout::label_with_key(Field::OverlayScale), layout::label_text(Field::OverlayScale));
    }
}
