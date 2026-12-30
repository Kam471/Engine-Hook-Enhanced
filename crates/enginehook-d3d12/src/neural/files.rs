//! Where NVIDIA's neural model is looked for. This program brings none.

use std::path::{Path, PathBuf};

pub const NEURAL: &str = "nvngx_dlssnr.dll";
/// Folders beside the program. Streamline's comes first: the library is told of
/// it again, so that the models Streamline has it load are still found.
pub const PLACES: [&str; 2] = [crate::streamline::FOLDER, "dlss"];

/// The folders the library is given. One whose neural model is not validly
/// signed is left out only while another folder has a sound one: by the owner's
/// choice this program does not refuse such a file, for this model alone.
/// NVIDIA's library has a check of its own, which is left as it is.
pub fn folders() -> Vec<PathBuf> {
    let Some(program) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(PathBuf::from)) else { return Vec::new() };
    of(&program, |file| match crate::streamline::signature_of(file) {
        Ok(()) => true,
        Err(why) => {
            tracing::warn!("neural rendering: {why}; NVIDIA did not make it as it is, and NVIDIA's driver may refuse it");
            false
        }
    })
}

fn of(program: &Path, signed: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    // Each folder there, and what its model is: none, sound or not.
    let there: Vec<(PathBuf, Option<bool>)> = PLACES
        .iter()
        .map(|place| program.join(place))
        .filter(|folder| folder.is_dir())
        .map(|folder| {
            let file = folder.join(NEURAL);
            let sound = file.is_file().then(|| signed(&file));
            (folder, sound)
        })
        .collect();
    let a_sound_one = there.iter().any(|(_, sound)| *sound == Some(true));
    there.into_iter().filter(|(_, sound)| !(a_sound_one && *sound == Some(false))).map(|(folder, _)| folder).collect()
}

/// Whether the model's file is there to be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    None,
    Unsigned,
    Sound,
}

pub fn state() -> State {
    let Some(program) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(PathBuf::from)) else { return State::None };
    state_of(&program, crate::streamline::signed)
}

fn state_of(program: &Path, signed: impl Fn(&Path) -> bool) -> State {
    let there: Vec<PathBuf> = PLACES.iter().map(|place| program.join(place).join(NEURAL)).filter(|file| file.is_file()).collect();
    match there.iter().any(|file| signed(file)) {
        true => State::Sound,
        false if there.is_empty() => State::None,
        false => State::Unsigned,
    }
}

/// Whether one of `folders` has the model.
pub fn found(folders: &[PathBuf]) -> bool {
    folders.iter().any(|folder| folder.join(NEURAL).is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_is_told_whether_the_file_is_there_and_sound() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(state_of(root.path(), |_| true), State::None);
        let second = root.path().join(PLACES[1]);
        std::fs::create_dir_all(&second).unwrap();
        std::fs::write(second.join(NEURAL), b"x").unwrap();
        assert_eq!(state_of(root.path(), |_| true), State::Sound);
        assert_eq!(state_of(root.path(), |_| false), State::Unsigned);
    }

    #[test]
    fn an_unsigned_model_is_taken_only_without_a_sound_one() {
        let root = tempfile::tempdir().unwrap();
        let [first, second] = PLACES.map(|place| root.path().join(place));
        assert!(of(root.path(), |_| true).is_empty());
        std::fs::create_dir_all(&first).unwrap();
        std::fs::create_dir_all(&second).unwrap();
        assert!(!found(&of(root.path(), |_| true)));
        std::fs::write(first.join(NEURAL), b"x").unwrap();
        assert_eq!(of(root.path(), |_| false), [first.clone(), second.clone()]);
        assert!(found(&of(root.path(), |_| false)));
        std::fs::write(second.join(NEURAL), b"x").unwrap();
        assert_eq!(of(root.path(), |file| file.starts_with(&second)), [second.clone()]);
        assert_eq!(of(root.path(), |_| true), [first, second]);
    }
}
