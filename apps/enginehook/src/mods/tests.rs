use std::path::Path;

use enginehook_mods::{Status, held, report};

fn put(mods: &Path, rel: &str, text: &[u8]) {
    let path = rel.split('/').fold(mods.to_path_buf(), |p, part| p.join(part));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A whole start with such a mod: no drive is taken and no plan given over.
#[test]
fn a_mod_of_which_no_file_is_left_is_not_in_use_and_does_not_mark_the_start() {
    let dir = tempfile::tempdir().unwrap();
    let mods = dir.path().join(enginehook_mods::DIR);
    put(&mods, "beside/data/test.meta", b"text");
    super::at_start(dir.path(), false);
    let written = std::fs::read_to_string(mods.join(enginehook_mods::OWN_DIR).join(report::FILE)).unwrap();
    assert!(written.contains("no_file_left") && !written.contains("active\""), "{written}");
    assert!(!held::is_marked(&mods), "a crash would hold the mods off for nothing");
    let seen = super::preview(dir.path(), false);
    assert_eq!((seen.mods[0].status, seen.state_of(0).sentence().as_str()), (Status::NoFileLeft, "Not used"));
}

#[test]
fn a_mod_with_some_files_left_is_in_use_with_those() {
    let dir = tempfile::tempdir().unwrap();
    let mods = dir.path().join(enginehook_mods::DIR);
    put(&mods, "some/data/test.meta", b"text");
    put(&mods, "some/data/common/packed.meta", b"RSC8....");
    put(&mods, "some/data/common/good.meta", b"text");
    let (scan, good) = super::read(&mods, false);
    assert_eq!((scan.mods[0].status, scan.order.len(), scan.mods[0].said.len()), (Status::Active, 1, 2));
    assert_eq!(scan.index.data.keys().collect::<Vec<_>>(), ["common/good.meta"]);
    let (folder, file) = &good[&(0, "common/good.meta".to_owned())];
    assert_eq!((folder.as_str(), file.key.as_str()), ("/some/data/common", "good.meta"));
}
