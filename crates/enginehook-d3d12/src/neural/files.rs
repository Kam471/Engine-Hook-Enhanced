//! Where NVIDIA's neural model is looked for. This program brings none.

use std::path::{Path, PathBuf};

pub const NEURAL: &str = "nvngx_dlssnr.dll";
/// Folders beside the program. Streamline's comes first: the library is told of
/// it again, so that the models Streamline has it load are still found.
pub const PLACES: [&str; 2] = [crate::streamline::FOLDER, "dlss"];

/// The folders the library is given. One whose neural model is not validly
/// signed is left out.
pub fn folders() -> Vec<PathBuf> {
    let Some(program) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(PathBuf::from)) else { return Vec::new() };
    of(&program, crate::streamline::signed)
}

fn of(program: &Path, signed: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    let sound = |folder: &PathBuf| {
        let file = folder.join(NEURAL);
        let sound = !file.is_file() || signed(&file);
        if !sound {
            tracing::warn!(file = %file.display(), "neural rendering: a file without a valid signature: its folder is left out");
        }
        sound
    };
    PLACES.iter().map(|place| program.join(place)).filter(|folder| folder.is_dir()).filter(sound).collect()
}

/// Whether one of `folders` has the model.
pub fn found(folders: &[PathBuf]) -> bool {
    folders.iter().any(|folder| folder.join(NEURAL).is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unsigned_model_takes_its_folder_out() {
        let root = tempfile::tempdir().unwrap();
        let [first, second] = PLACES.map(|place| root.path().join(place));
        assert!(of(root.path(), |_| true).is_empty());
        std::fs::create_dir_all(&first).unwrap();
        std::fs::create_dir_all(&second).unwrap();
        assert!(!found(&of(root.path(), |_| true)));
        std::fs::write(second.join(NEURAL), b"x").unwrap();
        assert_eq!(of(root.path(), |_| true), [first.clone(), second]);
        assert_eq!(of(root.path(), |_| false), [first]);
        assert!(found(&of(root.path(), |_| true)) && !found(&of(root.path(), |_| false)));
    }
}
