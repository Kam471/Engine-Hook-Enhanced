use std::os::windows::fs::MetadataExt as _;

use super::super::rest::tests::{keep, kept};
use super::super::rest::{NOT_KEPT, Original};
use super::super::texture_store::walk::tests::write_store;
use super::*;

/// Memory as the title's allocator gives it.
fn alloc(bytes: usize) -> *mut u8 {
    Box::leak(vec![0u128; bytes.div_ceil(16)].into_boxed_slice()).as_mut_ptr().cast()
}

fn wide(path: &str) -> Vec<u16> {
    path.encode_utf16().collect()
}

#[test]
fn a_file_is_found_by_its_path_in_the_game() {
    let (_dir, _, rest) = kept();
    let files = [rest];
    let found = |path: &str| find_in(&files, &wide(r"D:\Games\Title"), &wide(path)).is_some();
    assert!(found(r"D:\Games\Title\pack\world.rpf") && found("d:\\games\\title\\Pack/WORLD.rpf\0behind it"));
    for other in [r"D:\Games\Title\world.rpf", r"D:\Games\Title 2\pack\world.rpf", r"E:\pack\world.rpf", r"D:\Games\Title\pack\world.rpf.bak", ""] {
        assert!(!found(other), "{other}");
    }
    // As the file layer writes a long path.
    assert!(found(r"\\?\D:\Games\Title\pack\world.rpf"));
    assert!(find_in(&files, &wide(r"\\server\games"), &wide(r"\\?\UNC\server\games\pack\world.rpf")).is_some());
}

#[test]
fn a_list_that_would_lack_a_file_is_known() {
    let (_dir, _, rest) = kept();
    let listed = |path: &str| listed_in(&[rest], &wide(r"D:\Title"), &wide(path));
    for pattern in [r"D:\Title\pack\*", r"D:\Title\Pack/*.rpf", r"D:\Title\pack\world.rpf"] {
        assert!(listed(pattern), "{pattern}");
    }
    for pattern in [r"D:\Title\*", r"D:\Title\pack\sub\*", r"D:\Title\pack\other.rpf", r"E:\pack\*"] {
        assert!(!listed(pattern), "{pattern}");
    }
}

/// The object says what the title's own constructor reads from the file.
#[test]
fn the_title_s_object_of_an_archive_is_made_from_its_rest() {
    let (dir, archive, rest) = kept();
    let source = 0x1234 as *mut c_void;
    // SAFETY: made just now, and never freed.
    let file = unsafe { &*opened(rest, source, alloc).unwrap() };
    let on_disk = std::fs::metadata(dir.path().join("game/pack/world.rpf")).unwrap();
    assert_eq!((file.source, file.size, file.written), (source, on_disk.len(), on_disk.last_write_time()));
    assert!(file.position == 0 && file.nodes.is_null() && file.count == 0 && file.handle == -1);
    assert_eq!(file.trailer, archive[..16]);
}

#[test]
fn the_object_of_a_texture_file_has_its_nodes_and_what_follows_them() {
    let dir = tempfile::tempdir().unwrap();
    let title = dir.path().join("title");
    let path = write_store(&title, &[]);
    let mut bytes = std::fs::read(&path).unwrap();
    // A size of 40 bits and other bits above it.
    bytes[8..16].copy_from_slice(&(0xAB << 40 | 0x12_3456_7890u64).to_le_bytes());
    std::fs::write(&path, &bytes).unwrap();
    let rest = |original: &Original| {
        keep(dir.path(), &title, original);
        original.rest(dir.path()).unwrap()
    };
    let original = Original::of(&title, &path).unwrap();
    // SAFETY: made just now, and never freed.
    let file = unsafe { &*opened(&rest(&original), std::ptr::null_mut(), alloc).unwrap() };
    assert_eq!((file.size, file.count, file.handle), (0x12_3456_7890, 3, -1));
    // SAFETY: three nodes of 8 bytes, allocated by the call above.
    assert_eq!(unsafe { std::slice::from_raw_parts(file.nodes, 24) }, &bytes[16..40]);
    assert_eq!(file.trailer, bytes[40..56]);
    assert_eq!(opened(&rest(&original), std::ptr::null_mut(), |_| std::ptr::null_mut()).err(), Some(MEMORY));
    // More nodes than the file has room for. No conversion takes such a texture file.
    bytes[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    bytes.resize(17 << 20, 0);
    let path = title.join("nodes.rpf");
    std::fs::write(&path, &bytes).unwrap();
    let original = Original::of(&title, &path).unwrap();
    assert_eq!(opened(&rest(&original), std::ptr::null_mut(), alloc).err(), Some(NODES));
}

#[test]
fn a_plain_read_gets_the_bytes_of_the_original() {
    let (_dir, archive, rest) = kept();
    let source = File::taken_out(rest);
    let file = opened(rest, std::ptr::from_ref(&source).cast_mut().cast(), alloc).unwrap();
    for (from, bytes) in [(0usize, 16usize), (3, 0x1001), (0x1_0000, 16), (archive.len() - 0x30, 0x30)] {
        let mut out = vec![0; bytes];
        read_file(file, from as u64, out.as_mut_ptr(), bytes as u32);
        assert_eq!(out, archive[from..from + bytes], "{from:x}");
    }
    assert_eq!(source.place(0x1_0010, 1), Err(NOT_KEPT));
    source.close();
}

/// Only what is on the list and not in the folder is taken out; without a whole rest it
/// is needed itself.
#[test]
fn every_file_taken_out_has_a_whole_rest() {
    let dir = tempfile::tempdir().unwrap();
    let title = dir.path().join("title");
    let path = write_store(&title, &[]);
    let original = Original::of(&title, &path).unwrap();
    keep(dir.path(), &title, &original);
    gone::add(dir.path(), &original).unwrap();
    assert_eq!(rests(dir.path(), &title).map(|r| r.len()), Ok(0));
    std::fs::remove_file(&path).unwrap();
    assert_eq!(rests(dir.path(), &title).map(|r| r.len()), Ok(1));
    let [first, copy] = original.copies(dir.path());
    let whole = std::fs::read(&first).unwrap();
    // The end is among the bytes kept: only an open that reads them sees it.
    let short = [&whole[..whole.len() - 1], &[!whole[whole.len() - 1]]].concat();
    for (one, damaged) in [(&first, &short[..]), (&first, b"damaged"), (&copy, b"damaged")] {
        std::fs::write(one, damaged).unwrap();
        assert_eq!(rests(dir.path(), &title).map(|r| r.len()), Ok(1), "the other copy is whole");
        assert!(std::fs::read(&first).unwrap() == whole && std::fs::read(&copy).unwrap() == whole, "and is copied");
    }
    std::fs::write(&first, b"damaged").unwrap();
    std::fs::remove_file(copy).unwrap();
    assert_eq!(rests(dir.path(), &title).err(), Some(gone::NEEDED));
}
