use super::*;
use crate::dstorage::piece_store::convert;
use crate::dstorage::texture_store::{stamp, walk};

fn put(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b"x").unwrap();
}

/// A junction (no privilege needed); `false` where this session may not
/// follow one.
fn junction(link: &Path, target: &Path) -> bool {
    std::fs::create_dir_all(link.parent().unwrap()).unwrap();
    let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(target).output().unwrap();
    assert!(made.status.success(), "{made:?}");
    if target.exists() && std::fs::read_dir(link).is_err() {
        eprintln!("junctions cannot be followed here: not tested");
        return false;
    }
    true
}

/// `false` where this account may make no symbolic link.
fn file_link(link: &Path, target: &Path) -> bool {
    match std::os::windows::fs::symlink_file(target, link) {
        Ok(()) => true,
        Err(e) if e.raw_os_error() == Some(1314) => {
            eprintln!("symbolic links cannot be made here: not tested");
            false
        }
        Err(e) => panic!("{e}"),
    }
}

#[test]
fn plain_files_of_the_kind_at_any_depth_sorted() {
    let game = tempfile::tempdir().unwrap();
    for f in ["pack/b/b.RPF", "a.rpf", "data/t.ttpf", "readme.txt"] {
        put(&game.path().join(f));
    }
    assert_eq!(files(game.path(), "rpf").unwrap(), [game.path().join("a.rpf"), game.path().join("pack").join("b").join("b.RPF")]);
    assert_eq!(files(game.path(), "ttpf").unwrap(), [game.path().join("data").join("t.ttpf")]);
}

#[test]
fn a_folder_behind_a_junction_is_listed_under_its_name_in_the_game() {
    let (game, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    put(&other.path().join("deep/x.rpf"));
    put(&other.path().join("t.ttpf"));
    if !junction(&game.path().join("pack"), other.path()) {
        return;
    }
    let rpf = game.path().join("pack").join("deep").join("x.rpf");
    assert_eq!(files(game.path(), "rpf").unwrap(), [rpf.clone()]);
    // Both conversions have the list, and moving a file keeps its identity.
    let linked = (convert::archives(game.path()).unwrap(), stamp::stores(game.path(), &[]).unwrap());
    assert_eq!((linked.0[0].relative.as_str(), linked.1[0].relative.as_str()), ("pack\\deep\\x.rpf", "pack\\t.ttpf"));
    let written = std::fs::metadata(&rpf).unwrap().modified().unwrap();
    std::fs::remove_dir(game.path().join("pack")).unwrap();
    put(&rpf);
    std::fs::File::options().write(true).open(&rpf).unwrap().set_modified(written).unwrap();
    assert_eq!(convert::archives(game.path()).unwrap(), linked.0);
}

#[test]
fn a_file_behind_a_symbolic_link_is_listed() {
    let (game, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let target = other.path().join("elsewhere.bin");
    put(&target);
    let link = game.path().join("levels.rpf");
    if !file_link(&link, &target) {
        return;
    }
    assert_eq!(files(game.path(), "rpf").unwrap(), [link.clone()]);
    // Its target gone, it is refused; a dead link to another kind is not.
    std::fs::remove_file(&target).unwrap();
    assert_eq!(files(game.path(), "rpf"), Err(LINK_DEAD));
    assert_eq!(files(game.path(), "ttpf"), Ok(Vec::new()));
}

#[test]
fn a_junction_to_nothing_is_refused_by_name() {
    let (game, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    put(&game.path().join("a.rpf"));
    let target = other.path().join("gone");
    std::fs::create_dir(&target).unwrap();
    if !junction(&game.path().join("pack"), &target) {
        return;
    }
    assert_eq!(files(game.path(), "rpf").unwrap().len(), 1);
    std::fs::remove_dir(&target).unwrap();
    assert_eq!(files(game.path(), "rpf"), Err(LINK_DEAD));
    assert_eq!(walk::stores(game.path()), Err(LINK_DEAD));
    assert_eq!(convert::archives(game.path()), Err(LINK_DEAD));
}

#[test]
fn a_link_back_into_itself_is_refused_by_name() {
    let base = tempfile::tempdir().unwrap();
    let game = base.path().join("game");
    put(&game.join("a.rpf"));
    // To the game's folder, and to one that holds it.
    for target in [&game, base.path()] {
        let link = game.join("pack").join("back");
        if !junction(&link, target) {
            return;
        }
        assert_eq!(files(&game, "rpf"), Err(LINK_CYCLE), "{}", target.display());
        std::fs::remove_dir(&link).unwrap();
    }
    // Two folders that lead to each other.
    let other = tempfile::tempdir().unwrap();
    put(&other.path().join("b.rpf"));
    assert!(junction(&game.join("out"), other.path()));
    assert_eq!(files(&game, "rpf").unwrap().len(), 2);
    assert!(junction(&other.path().join("home"), &game));
    assert_eq!(files(&game, "rpf"), Err(LINK_CYCLE));
}
