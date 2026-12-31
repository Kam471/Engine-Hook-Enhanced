//! The prewarm's staging rules, archive checks and read landing (no device,
//! no cache).

use super::*;

fn id(staging_offset: u64, destination_size: u32) -> ReadId {
    ReadId { archive: 0, offset: 0, source_size: destination_size, destination_size, codec: 0, staging_offset }
}

#[test]
fn trailing_read_cannot_hide_a_hole_in_reused_scratch() {
    let whole = [(0, 128)];
    assert_eq!(staging_len(&[id(0, 64), id(128, 16)], 128, &whole), Err(UNCOVERED));
    assert_eq!(staging_len(&[id(0, 64), id(160, 16)], 128, &whole), Err(UNCOVERED));
    assert_eq!(staging_len(&[id(0, 128), id(160, 16)], 128, &whole), Ok(176));
}

#[test]
fn the_reads_must_cover_the_image_once() {
    let whole = [(0, 128)];
    assert_eq!(staging_len(&[id(0, 64), id(64, 64)], 128, &whole), Ok(128));
    assert_eq!(staging_len(&[id(64, 64), id(0, 64)], 128, &whole), Ok(128), "in any order");
    assert_eq!(staging_len(&[id(0, 64), id(64, 96)], 128, &whole), Ok(160), "a read may end past the image");
    assert_eq!(staging_len(&[id(0, 64)], 128, &whole), Err(UNCOVERED));
    assert_eq!(staging_len(&[id(0, 64), id(80, 48)], 128, &whole), Err(UNCOVERED), "a hole");
    assert_eq!(staging_len(&[id(0, 64), id(32, 96)], 128, &whole), Err(OVERLAP));
    assert_eq!(staging_len(&[], 128, &whole), Err(UNCOVERED));
}

#[test]
fn an_upgrade_reads_only_the_mips_it_wants() {
    // The first upgrade: the smallest mips, at the start of the whole image.
    assert_eq!(staging_len(&[id(0, 64)], 1024, &[(0, 64)]), Ok(1024));
    // A later one: a finer mip behind those the texture has.
    assert_eq!(staging_len(&[id(64, 64), id(128, 128)], 1024, &[(64, 256)]), Ok(1024));
    assert_eq!(staging_len(&[id(64, 64)], 1024, &[(0, 128)]), Err(UNCOVERED), "its start is missing");
    assert_eq!(staging_len(&[id(64, 64)], 1024, &[(64, 192)]), Err(UNCOVERED), "its end is missing");
    assert_eq!(staging_len(&[id(0, 64), id(512, 64)], 1024, &[(0, 64), (512, 576)]), Ok(1024), "the slices of an array");
}

#[test]
fn only_a_changed_archive_or_key_leaves_the_list() {
    assert!(drops(ARCHIVE_CHANGED) && drops(ARCHIVE_MISSING) && drops(KEY_MISMATCH));
    for kept in [UNCOVERED, OVERLAP, CODEC, ARCHIVE_READ, SIZE, PANICKED, WALK_MISMATCH] {
        assert!(!drops(kept), "{}", kept.name());
    }
}

fn wide(p: &std::path::Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    p.as_os_str().encode_wide().collect()
}

#[test]
fn an_archive_is_read_only_under_the_identity_play_keyed_on() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.rpf");
    std::fs::write(&path, (0..=255u8).collect::<Vec<_>>()).unwrap();
    let archives = Archives { root: wide(dir.path()), open: Mutex::new(HashMap::new()) };
    let (len, written) = crate::dstorage::texture_store::stored::file_stamp(&wide(&path));
    let identity = crate::dstorage::texture_store::stored::archive_identity(&wide(std::path::Path::new("a.rpf")), len, written);
    assert!(archives.open(&wide(&path), identity).is_ok());
    assert_eq!(archives.open(&wide(&path), identity ^ 1).err(), Some(ARCHIVE_CHANGED));
    assert_eq!(archives.open(&wide(&dir.path().join("none.rpf")), 0).err(), Some(ARCHIVE_MISSING));
}

#[test]
fn a_plain_read_lands_at_its_staging_offset() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.rpf");
    let bytes: Vec<u8> = (0..=255u8).collect();
    std::fs::write(&path, &bytes).unwrap();
    let file = std::fs::File::open(&path).unwrap();
    let mut work = Work { staging: vec![0; 32], ..Work::default() };
    let read = ListedRead { id: ReadId { archive: 0, offset: 100, source_size: 16, destination_size: 16, codec: 0, staging_offset: 8 }, path: Vec::new() };
    land(&mut work, &file, &read).unwrap();
    assert_eq!(&work.staging[8..24], &bytes[100..116]);
    assert!(work.staging[..8].iter().chain(&work.staging[24..]).all(|&b| b == 0));
    // Past the archive's end, a plain read of other sizes, an unknown codec.
    let past = ListedRead { id: ReadId { offset: 250, ..read.id }, ..read.clone() };
    assert_eq!(land(&mut work, &file, &past), Err(ARCHIVE_READ));
    let sizes = ListedRead { id: ReadId { source_size: 8, ..read.id }, ..read.clone() };
    assert_eq!(land(&mut work, &file, &sizes), Err(CODEC));
    let unknown = ListedRead { id: ReadId { codec: 0x30, ..read.id }, ..read.clone() };
    assert_eq!(land(&mut work, &file, &unknown), Err(CODEC));
    let outside = ListedRead { id: ReadId { staging_offset: 30, ..read.id }, ..read };
    assert_eq!(land(&mut work, &file, &outside), Err(SIZE));
}

#[test]
fn a_zlib_read_inflates_with_plays_decoder() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("z.rpf");
    // RFC 1950 stream of 16 x 0x41 (stored block).
    let raw = [0x41u8; 16];
    let mut z = vec![0x78, 0x01, 0x01, 16, 0, !16u8, 0xFF];
    z.extend_from_slice(&raw);
    let adler = {
        let (mut a, mut b) = (1u32, 0u32);
        for &x in &raw {
            a = (a + u32::from(x)) % 65521;
            b = (b + a) % 65521;
        }
        (b << 16) | a
    };
    z.extend_from_slice(&adler.to_be_bytes());
    std::fs::write(&path, &z).unwrap();
    let file = std::fs::File::open(&path).unwrap();
    let mut work = Work { staging: vec![0; 16], ..Work::default() };
    let read = ListedRead { id: ReadId { archive: 0, offset: 0, source_size: z.len() as u32, destination_size: 16, codec: 1, staging_offset: 0 }, path: Vec::new() };
    land(&mut work, &file, &read).unwrap();
    assert_eq!(work.staging, raw);
}

#[test]
fn every_codec_code_names_its_codec() {
    for codec in [Codec::Plain, Codec::Zlib, Codec::Bcpack { bc: 1 }, Codec::Bcpack { bc: 7 }, Codec::ZlibBcpack { bc: 3 }] {
        assert_eq!(Codec::of_code(codec.code()), Some(codec));
    }
    assert_eq!(Codec::of_code(0x10), None);
    assert_eq!(Codec::of_code(2), None);
}

/// A unit's bytes ([`staged`]) are all its conversion reads: with every other
/// byte of the image left at zero (its reads not done) the converted unit is
/// the same, so a new unit of a page costs only the reads that hold it.
#[test]
fn a_unit_is_converted_from_its_own_reads_alone() {
    use crate::dstorage::textures::stream::tests::{BC1_1024, BC7_TALL, CUBE_BC7_128, XG_ARRAY, build, cube_record};
    use crate::dstorage::textures::stream::{self, LayoutRecord};
    use crate::dstorage::texture_store::units::{UnitId, coarsest_mip, spans};
    let device = enginehook_contract::test_card::warp().device();
    for pair in [BC1_1024, BC7_TALL, XG_ARRAY, CUBE_BC7_128] {
        let record = if pair == CUBE_BC7_128 { cube_record(pair) } else { LayoutRecord::from_bytes(&build(pair.0, pair.1)) };
        let texture = stream::texture(&record).unwrap();
        let facts = convert_list::Facts::of_desc(&record.desc).unwrap();
        let top = if record.chains() { record.streams() - 1 } else { 0 };
        let size = stream::chain_layout(&texture, top).unwrap().size;
        let full: Vec<u8> = (0..size).map(|i| (i.wrapping_mul(0x9E37_79B9) >> 13) as u8).collect();
        let plan = facts.plan();
        for span in spans(&texture, top, top, texture.desc.mips - 1, coarsest_mip(&record).unwrap()).unwrap() {
            let id = UnitId { first: span.first, count: span.count, top, archive: 0, logical: 0, size: 0, codecs: 0 };
            let unit = Unit { id, key: unit_key(&record.desc, &facts, &id) };
            let listed = Listed { desc: record.desc, facts, top, image: size, units: vec![unit], reads: Vec::new() };
            let (lo, hi) = staged(&listed, &unit).unwrap();
            assert_eq!((lo, hi), (span.lo, span.hi));
            let mut own = vec![0u8; full.len()];
            own[lo as usize..hi as usize].copy_from_slice(&full[lo as usize..hi as usize]);
            let (mut want, mut got) = (Vec::new(), Vec::new());
            ChainSource::new(&plan, &full, top).unwrap().convert(&device, span.first, span.count, &mut want).unwrap();
            ChainSource::new(&plan, &own, top).unwrap().convert(&device, span.first, span.count, &mut got).unwrap();
            assert!(want.iter().any(|&b| b != 0));
            assert!(want == got, "{pair:x?} unit {}..+{}", span.first, span.count);
        }
    }
}

#[test]
fn only_the_reads_that_touch_a_missing_unit_are_done() {
    let wanted = [(0u64, 100u64), (300, 400)];
    let done: Vec<u64> = (0..8).map(|i| i * 64).filter(|&at| needed(&id(at, 64), &wanted)).collect();
    assert_eq!(done, vec![0, 64, 256, 320, 384]);
    assert!(!needed(&id(0, 64), &[]));
}

/// A `.ttpf` store that was taken out on purpose counts as there, as long as nothing has
/// to be made of it.
#[test]
fn a_store_that_is_gone_on_purpose_is_needed_only_for_what_is_missing() {
    use crate::dstorage::rest::{Original, tests::keep};
    use crate::dstorage::texture_store::settle::tests::{Game, entries};
    let game = Game::new();
    let root = game.converted.path();
    let title = game.ttpf.ancestors().nth(3).unwrap();
    let original = Original::of(title, &game.ttpf).unwrap();
    let stamp = || super::super::stamp::current_stamp(root, title, "img").unwrap();
    let (all, before) = (entries(root).unwrap(), stamp());
    assert_eq!(gone::add(root, &original), Err(crate::dstorage::rest::IO), "nothing was kept of it");
    keep(root, title, &original);
    gone::add(root, &original).unwrap();
    std::fs::remove_file(&game.ttpf).unwrap();
    assert_eq!(stamp(), before);
    let report = game.convert(&AtomicBool::new(false)).unwrap();
    assert!(report.walk.already == all && report.walk.converted == 0 && report.walk.refused.is_empty() && report.stores == 1, "{report:?}");
    assert_eq!(entries(root), Ok(all));
    // One unit less: nothing is changed and the store has to come back.
    let store = game.open();
    let key = store.entries().unwrap().next().unwrap().0;
    store.drop_wait(key).unwrap();
    store.finish().unwrap();
    drop(store);
    assert_eq!(game.convert(&AtomicBool::new(false)).err(), Some(gone::NEEDED));
    assert_eq!(entries(root), Ok(all - 1));
}

/// A `.ttpf` store that was replaced takes the units of the old one along at the end of
/// the conversion of the new one; one that is not there keeps its own. A unit that says
/// nothing of itself stays: play may have asked for it.
#[test]
fn a_finished_conversion_removes_the_units_of_a_replaced_store() {
    use crate::dstorage::texture_store::settle::tests::{Game, entries};
    let game = Game::new();
    let held = || entries(game.converted.path()).unwrap() - 1;
    let all = held() + 1;
    let store = game.open();
    store.put_wait(enginehook_cache::Key::from_content([9; 16]), KIND_TEXTURE_MIPS_BLOCKS, 4, vec![1; 4]).unwrap();
    store.finish().unwrap();
    drop(store);
    let written = std::fs::metadata(&game.ttpf).unwrap().modified().unwrap();
    std::fs::OpenOptions::new().write(true).open(&game.ttpf).unwrap().set_modified(written + std::time::Duration::from_secs(10)).unwrap();
    assert_eq!(game.convert(&AtomicBool::new(true)).err(), Some(CANCELLED));
    assert_eq!(held(), all, "an interrupted conversion removes nothing");
    let report = game.convert(&AtomicBool::new(false)).unwrap();
    assert_eq!((report.walk.already, report.walk.converted, held()), (0, all, all), "each unit again, and the old ones are gone");
    std::fs::remove_file(&game.ttpf).unwrap();
    game.convert(&AtomicBool::new(false)).unwrap();
    assert_eq!(held(), all);
}
