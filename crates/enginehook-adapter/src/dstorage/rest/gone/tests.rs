use super::super::tests::keep;
use super::*;

/// A game of two texture files whose rests are kept, and the folder of the rests.
fn game() -> (tempfile::TempDir, PathBuf, [Original; 2]) {
    let dir = tempfile::tempdir().unwrap();
    let title = dir.path().join("title");
    let first = crate::dstorage::texture_store::walk::tests::write_store(&title, &[]);
    let second = title.join("a name.ttpf");
    std::fs::copy(&first, &second).unwrap();
    let originals = [first, second].map(|path| Original::of(&title, &path).unwrap());
    originals.iter().for_each(|o| keep(dir.path(), &title, o));
    (dir, title, originals)
}

#[test]
fn the_list_is_read_from_the_copy_that_is_whole() {
    let (dir, _, [a, b]) = game();
    let assets = dir.path();
    assert_eq!(listed(assets), Ok(Vec::new()));
    add(assets, &a).unwrap();
    add(assets, &b).unwrap();
    add(assets, &a).unwrap();
    let both = vec![b, a];
    assert_eq!(listed(assets).as_ref(), Ok(&both), "each once, in order");
    let [first, copy] = copies(assets);
    let whole = std::fs::read_to_string(&first).unwrap();
    for bad in [&whole[..whole.len() - 1], &whole.replacen("a name", "b name", 1), "", &whole.replacen(" 1\n", " 2\n", 1)] {
        std::fs::write(&first, bad).unwrap();
        assert_eq!(listed(assets).as_ref(), Ok(&both), "{bad}");
    }
    // None is whole: what is kept says which originals can be missed.
    std::fs::write(&copy, "nor this").unwrap();
    let all = || listed(assets).map(|mut list| {
        list.sort_by(|a, b| a.relative.cmp(&b.relative));
        list
    });
    assert_eq!(all().as_ref(), Ok(&both), "never taken as empty");
    std::fs::remove_file(&first).unwrap();
    assert_eq!(all().as_ref(), Ok(&both));
    add(assets, &both[0]).unwrap();
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), whole, "written whole again");
}

#[test]
fn only_a_file_that_is_covered_goes_on_the_list() {
    let (dir, _, [a, b]) = game();
    let other = Original { size: a.size + 1, ..a.clone() };
    assert_eq!(add(dir.path(), &other), Err(NOT_COVERED), "the rest is of the file as it was");
    let copies = b.copies(dir.path());
    std::fs::write(&copies[1], b"damaged").unwrap();
    assert_eq!(add(dir.path(), &b), Err(super::super::DAMAGED), "both copies have to be whole");
    assert_eq!(listed(dir.path()), Ok(Vec::new()));
}

#[test]
fn another_file_of_the_same_name_takes_the_old_one_off_the_list() {
    let (dir, title, [a, b]) = game();
    let assets = dir.path();
    add(assets, &a).unwrap();
    add(assets, &b).unwrap();
    let path = title.join(&b.relative);
    let mut bytes = std::fs::read(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(absent(assets, &title, "TTPF"), Ok(vec![b.clone()]));
    // The same file again is there, and stays on the list.
    std::fs::write(&path, &bytes).unwrap();
    assert!(absent(assets, &title, "ttpf").unwrap().is_empty() && listed(assets).unwrap().len() == 2);
    // An update brought another one: its own rest is written.
    bytes.push(0);
    std::fs::write(&path, &bytes).unwrap();
    keep(assets, &title, &Original::of(&title, &path).unwrap());
    assert_eq!(listed(assets), Ok(vec![a]));
}

#[test]
fn the_player_is_told_which_files_and_how_much() {
    let of = |name: &str| Original { relative: name.to_owned(), identity: 1, size: 40_000_000_000, written: 0 };
    let text = needed_text(&["levels.rpf"].map(of));
    assert_eq!(text, "Files of the game are needed again: levels.rpf (40.0 GB). Put them back in the game folder, then start again. The converted files were not changed.");
    assert!(needed_text(&["a", "b", "c", "d", "e", "f"].map(of)).contains("a, b, c, d and 2 more (240.0 GB)"));
}
