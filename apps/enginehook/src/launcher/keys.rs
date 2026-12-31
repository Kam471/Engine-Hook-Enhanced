//! The Keys page: the player's bindings (`enginehook_keys::bindings`), kept
//! as the text of their file so that lines written by hand stay.

use std::path::Path;

use anyhow::{Context, Result, bail};
use enginehook_keys::bindings::{self, Action, Bindings, Keys, Lost, MOST_KEYS, Read};
pub(super) use enginehook_keys::controls::key_of_message as of_message;
use enginehook_settings::file;
use enginehook_settings::hub::shortcuts::printed_name;

pub(super) struct KeyFile {
    text: String,
    read: Read,
}

impl Default for KeyFile {
    fn default() -> Self {
        KeyFile::of(bindings::file_text(&Bindings::default()))
    }
}

impl KeyFile {
    fn of(text: String) -> KeyFile {
        KeyFile { read: Read::of(&text), text }
    }

    /// The first line the game would not use.
    pub fn wrong(&self) -> Option<&String> {
        self.read.wrong.first()
    }

    pub fn load(path: &Path) -> Result<KeyFile> {
        bindings::bring_up_to_date(path, || file::frame_log_key(&path.with_file_name(file::FILE_NAME))).with_context(|| format!("bringing {} up to date", path.display()))?;
        bindings::load(path).map(KeyFile::of).with_context(|| format!("reading {}", path.display()))
    }

    /// The file with other keys for `action`, saved.
    fn saved(&self, path: &Path, action: Action, keys: Keys) -> Result<KeyFile> {
        let next = KeyFile::of(bindings::with_keys(&self.text, action, keys));
        bindings::save(path, &next.text).with_context(|| format!("writing {}", path.display()))?;
        Ok(next)
    }

    /// `key` in the place of the action's first key; its other keys stay.
    pub fn with_first(&self, path: &Path, action: Action, key: u8) -> Result<KeyFile> {
        let name = bindings::key_name(key);
        if !bindings::fits(action, key) {
            bail!("{} cannot have the key {name}", action.about().label);
        }
        if let Some(own) = self.read.bindings.own(key).filter(|&own| own != action) {
            bail!("{name} is EngineHook's own key: {}. Give that another key first, or none", own.about().label);
        }
        let others = self.read.written.keys(action).iter().skip(1).filter(|&k| k != key);
        let all: Vec<u8> = std::iter::once(key).chain(others).take(MOST_KEYS).collect();
        self.saved(path, action, Keys::of(&all))
    }

    pub fn with_default(&self, path: &Path, action: Action) -> Result<KeyFile> {
        self.saved(path, action, action.about().default)
    }

    pub fn with_none(&self, path: &Path, action: Action) -> Result<KeyFile> {
        self.saved(path, action, Keys::default())
    }

    /// Whether the player chose other keys than the default ones, or none.
    pub fn changed(&self, action: Action) -> bool {
        self.read.written.keys(action) != &action.about().default
    }

    /// The first key of `action`, for a text that names it.
    pub fn first(&self, action: Action, printed: &[u8; 26]) -> Option<String> {
        self.read.bindings.keys(action).iter().next().map(|key| printed_name(key, printed))
    }

    /// The keys as the player's keyboard prints them.
    pub fn shown(&self, action: Action, printed: &[u8; 26]) -> String {
        let keys = self.read.bindings.keys(action);
        if keys.is_empty() {
            return "No key".to_owned();
        }
        keys.iter().map(|key| printed_name(key, printed)).collect::<Vec<_>>().join(", ")
    }

    pub fn help(&self, action: Action) -> String {
        let help = action.about().help;
        let shared: Vec<&str> = self.read.bindings.shared_with(action).map(|a| a.label).collect();
        let mut help = if shared.is_empty() { help.to_owned() } else { format!("{help}. Same key as: {}", shared.join("; ")) };
        let name = |lost: &Lost| bindings::key_name(lost.key);
        for lost in self.read.lost.iter().filter(|lost| lost.action == action) {
            help += &format!(". {} is EngineHook's own key: {}", name(lost), lost.to.about().label);
        }
        for lost in self.read.lost.iter().filter(|lost| lost.to == action) {
            help += &format!(". {} no longer does: {}", name(lost), lost.action.about().label);
        }
        help
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const US: [u8; 26] = *b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";

    #[test]
    fn a_new_key_takes_the_first_place_and_is_in_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.ini");
        let keys = KeyFile::load(&path).unwrap().with_first(&path, Action::A, b'G').unwrap();
        assert_eq!(keys.shown(Action::A, &US), "G");
        let again = KeyFile::load(&path).unwrap().with_first(&path, Action::A, 0x0D).unwrap();
        assert_eq!(again.shown(Action::A, &US), "Enter");
        let back = again.with_default(&path, Action::A).unwrap();
        assert_eq!(back.shown(Action::Rb, &US), "Q, Mouse5");
        assert!(back.with_first(&path, Action::A, 0x78).is_err(), "F9 is the program's");
        assert!(back.wrong().is_none());
    }

    #[test]
    fn the_programs_own_keys_are_changed_removed_and_restored_like_the_others() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.ini");
        let start = KeyFile::load(&path).unwrap();
        assert_eq!(start.shown(Action::FullScreen, &US), "F11, Alt+Enter");
        assert_eq!(start.first(Action::RecordFrames, &US).as_deref(), Some("F5"));
        let gone = start.with_none(&path, Action::RecordFrames).unwrap();
        assert!(gone.changed(Action::RecordFrames) && gone.first(Action::RecordFrames, &US).is_none());
        assert_eq!(gone.shown(Action::RecordFrames, &US), "No key");
        let used = gone.with_first(&path, Action::X, 0x74).unwrap();
        assert_eq!(used.shown(Action::X, &US), "F5", "a freed key is the game's");
        let why = used.with_first(&path, Action::X, 0x79).err().unwrap().to_string();
        assert_eq!(why, "F10 is EngineHook's own key: Settings menu. Give that another key first, or none");
        assert!(used.with_first(&path, Action::SettingsMenu, 5).is_err(), "no button of the mouse");
        // The other way round the program's own wins, and both rows say it.
        let menu = used.with_first(&path, Action::SettingsMenu, b'M').unwrap();
        assert_eq!((menu.shown(Action::SettingsMenu, &US), menu.shown(Action::View, &US)), ("M".into(), "No key".into()));
        assert!(menu.help(Action::SettingsMenu).ends_with(". M no longer does: Map"));
        assert!(menu.help(Action::View).ends_with(". M is EngineHook's own key: Settings menu"));
        assert!(!menu.changed(Action::View), "its line still has it");
        let back = menu.with_default(&path, Action::SettingsMenu).unwrap();
        assert_eq!((back.shown(Action::SettingsMenu, &US), back.shown(Action::View, &US)), ("F10".into(), "M".into()));
    }

    /// The key of the frame log was in the settings file.
    #[test]
    fn an_older_settings_file_hands_its_key_over_once() {
        let dir = tempfile::tempdir().unwrap();
        let (path, settings) = (dir.path().join("keys.ini"), dir.path().join(file::FILE_NAME));
        std::fs::write(&settings, "frame_log_key = F12\n").unwrap();
        assert_eq!(KeyFile::load(&path).unwrap().shown(Action::RecordFrames, &US), "F12", "no keys file yet");
        std::fs::write(&settings, "frame_log_key = off\n").unwrap();
        assert_eq!(KeyFile::load(&path).unwrap().shown(Action::RecordFrames, &US), "F12", "once");
        std::fs::write(&path, "Format = 4\n# mine\nY = G\n").unwrap();
        let read = KeyFile::load(&path).unwrap();
        assert_eq!((read.shown(Action::RecordFrames, &US), read.shown(Action::Y, &US)), ("No key".into(), "G".into()));
        assert!(std::fs::read_to_string(&path).unwrap().contains("# mine\n"));
        std::fs::write(&path, "Format = 4\n").unwrap();
        std::fs::write(&settings, "frame_log_key = F9\n").unwrap();
        assert_eq!(KeyFile::load(&path).unwrap().shown(Action::RecordFrames, &US), "F5", "what it cannot be is the default");
    }

    #[test]
    fn a_key_used_twice_is_said() {
        let dir = tempfile::tempdir().unwrap();
        let keys = KeyFile::default().with_first(&dir.path().join("k.ini"), Action::Y, b'R').unwrap();
        assert!(keys.help(Action::Y).ends_with("Same key as: Reload, hit"));
        assert_eq!(keys.help(Action::X), Action::X.about().help);
    }

    #[test]
    fn letters_are_taken_by_place_and_shown_as_printed() {
        let at = |scan: isize| scan << 16;
        assert_eq!(of_message(u16::from(b'Z'), at(0x11)), Some(b'W'), "a French keyboard");
        assert_eq!(of_message(0x20, at(0x39)), Some(0x20));
        assert_eq!(of_message(0x6F, at(0x35) | 1 << 24), Some(0x6F));
        assert_eq!(of_message(u16::from(b'M'), at(0x27)), None);
        let mut french = US;
        french[usize::from(b'W' - b'A')] = b'Z';
        assert_eq!(KeyFile::default().shown(Action::Forward, &french), "Z");
    }
}
