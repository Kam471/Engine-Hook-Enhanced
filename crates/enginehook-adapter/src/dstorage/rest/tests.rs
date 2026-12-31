use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use enginehook_formats::rpf9::toc::{CODEC_ZLIB, Piece};
use enginehook_formats::rpf9::walk::{Class, Located, Part};

use super::make::{CANCELLED, CHANGED, Made, in_reads, make_with, merged, pending};
use super::*;
use crate::dstorage::texture_store::walk::tests::write_store;

const MIB: usize = 1 << 20;
/// An archive the size of one that is worth a rest, not a whole number of pages.
const SIZE: usize = 17 * MIB + 0x130;

fn noise(len: usize) -> Vec<u8> {
    let mut x = 0x9E37_79B9u32;
    std::iter::repeat_with(|| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x as u8
    })
    .take(len)
    .collect()
}

fn piece(offset: u64, source: u32, codec: u8) -> Part {
    let piece = Piece { source, pad: 0, destination: 0x1_0000, codec };
    Part::Piece(Located { offset, piece, class: Class::File, logical: 0, resource: None })
}

/// An index, a resource with its header slot, a stored piece, an entry far behind them
/// and the end that no index names; two packed pieces are not kept.
fn parts() -> Vec<Part> {
    vec![
        Part::Plain { offset: 0, bytes: 0x1234 },
        Part::Head(0x1_0000),
        piece(0x1_0010, 0x4000, CODEC_ZLIB),
        piece(0x1_4010, 0x800, 0),
        piece(0x2_0000, 5 * MIB as u32, CODEC_ZLIB),
        Part::Plain { offset: 9 * MIB as u64, bytes: 0x10 },
        Part::Plain { offset: 10 * MIB as u64, bytes: 0 },
        Part::Plain { offset: SIZE as u64 - 0x30, bytes: 0x30 },
    ]
}

/// Keeps what only `original` has: its first page.
pub(in crate::dstorage) fn keep(assets: &Path, title: &Path, original: &Original) {
    let index = |_: &File, _: u64, each: &mut dyn FnMut(Part)| {
        each(Part::Plain { offset: 0, bytes: 16 });
        Ok(())
    };
    make_with(assets, title, std::slice::from_ref(original), &index, 1, &AtomicBool::new(false), &|_, _, _, _, _| {}).unwrap();
}

/// An archive, and the rest that is kept of it: the folders, its bytes, the rest.
pub(in crate::dstorage) fn kept() -> (tempfile::TempDir, Vec<u8>, &'static Rest) {
    let game = Game::new();
    game.make(&parts()).unwrap();
    let rest = Rest::open(&game.copies()[0]).unwrap();
    (game.dir, game.archive, Box::leak(Box::new(rest)))
}

/// A game with an archive and a texture file, and the folder of the converted files.
struct Game {
    dir: tempfile::TempDir,
    archive: Vec<u8>,
    walked: AtomicUsize,
    go: AtomicBool,
}

impl Game {
    fn new() -> Game {
        let dir = tempfile::tempdir().unwrap();
        let archive = noise(SIZE);
        std::fs::create_dir_all(dir.path().join("game/pack")).unwrap();
        std::fs::write(dir.path().join("game/pack/world.rpf"), &archive).unwrap();
        write_store(&dir.path().join("game"), &[]);
        Game { dir, archive, walked: AtomicUsize::new(0), go: AtomicBool::new(false) }
    }

    fn title(&self) -> PathBuf {
        self.dir.path().join("game")
    }

    fn pending(&self) -> Vec<Original> {
        pending(self.dir.path(), &self.title()).unwrap()
    }

    /// A pass over what is missing, with `parts` as what the archives' indexes say.
    fn make(&self, parts: &[Part]) -> Result<Made, Refusal> {
        let index = |_: &File, _: u64, each: &mut dyn FnMut(Part)| {
            self.walked.fetch_add(1, Ordering::Relaxed);
            parts.iter().for_each(|p| each(*p));
            Ok(())
        };
        make_with(self.dir.path(), &self.title(), &self.pending(), &index, 3, &self.go, &|_, _, _, _, _| {})
    }

    fn copies(&self) -> [PathBuf; 2] {
        Original::of(&self.title(), &self.title().join("pack/world.rpf")).unwrap().copies(self.dir.path())
    }
}

#[test]
fn a_rest_answers_with_the_bytes_of_the_original_or_not_at_all() {
    let game = Game::new();
    assert_eq!(game.pending().iter().map(|o| o.relative.as_str()).collect::<Vec<_>>(), ["pack\\world.rpf", "data\\ttdb\\test.ttpf"]);
    let made = game.make(&parts()).unwrap();
    assert_eq!((made.rests, made.whole), (2, 0));
    assert_eq!(game.copies()[1], game.dir.path().join("game/pack\\world.rpf.rest.copy"), "beside the converted files, by its path in the game");
    for copy in game.copies() {
        let rest = Rest::open(&copy).unwrap();
        assert_eq!((rest.head.original.size, rest.head.whole), (SIZE as u64, false));
        for (from, to) in [(0, 0x2000), (0x1234, 0x1235), (0x1_0000, 0x1_0010), (0x1_4000, 0x1_5000), (0x1_4010, 0x1_4810), (9 * MIB, 9 * MIB + 0x1000), (SIZE - 0x130, SIZE)] {
            let mut got = vec![0; to - from];
            rest.read(from as u64, &mut got).unwrap();
            assert_eq!(got, game.archive[from..to], "{from:x}..{to:x}");
        }
        for (from, len, why) in [
            (0x1_0010, 16, "a packed piece"),
            (0x1_0000, 32, "a header slot and what follows it"),
            (0x1FF0, 0x20, "over the end of what is kept"),
            (0x2_0000, 1, "another packed piece"),
            (10 * MIB, 1, "an entry of no bytes"),
            (SIZE - 1, 2, "past the end of the original"),
        ] {
            assert_eq!(rest.read(from as u64, &mut vec![0; len]), Err(NOT_KEPT), "{why}");
        }
    }
    assert!(game.pending().is_empty(), "nothing is left to do");
}

#[test]
fn a_rest_of_textures_has_what_the_title_reads_at_its_open() {
    let game = Game::new();
    game.make(&parts()).unwrap();
    let path = game.title().join("data/ttdb/test.ttpf");
    let bytes = std::fs::read(&path).unwrap();
    let rest = Rest::open(&Original::of(&game.title(), &path).unwrap().copies(game.dir.path())[0]).unwrap();
    // The node table with its trailer, and the header behind it.
    for at in [0..0x10 + 8 * 3 + 0x10, 0x100..0x110] {
        let mut got = vec![0; at.len()];
        rest.read(at.start as u64, &mut got).unwrap();
        assert_eq!(got, bytes[at]);
    }
    assert_eq!(rest.head.original.size, bytes.len() as u64);
}

#[test]
fn a_damaged_or_lost_copy_is_made_from_the_other_one() {
    let game = Game::new();
    game.make(&parts()).unwrap();
    let walked = game.walked.load(Ordering::Relaxed);
    let [first, second] = game.copies();
    let whole = std::fs::read(&first).unwrap();
    // A changed byte of what is kept: only an open that reads all of it sees it.
    let mut damaged = whole.clone();
    *damaged.last_mut().unwrap() ^= 1;
    std::fs::write(&first, &damaged).unwrap();
    assert!(game.pending().is_empty());
    assert_eq!(Rest::open(&first).err(), Some(DAMAGED));
    // One whose head or length is not right is seen at once.
    let mut other_head = whole.clone();
    other_head[8] ^= 1;
    for (bad, cause) in [(other_head, "a changed head"), (whole[..whole.len() - 1].to_vec(), "a short file"), (whole[..40].to_vec(), "less than a head"), (Vec::new(), "nothing")] {
        std::fs::write(&first, bad).unwrap();
        assert_eq!(game.pending().len(), 1, "{cause}");
        game.make(&[]).unwrap();
        assert!(std::fs::read(&first).unwrap() == whole, "{cause}");
    }
    std::fs::remove_file(&second).unwrap();
    game.make(&[]).unwrap();
    assert!(std::fs::read(&second).unwrap() == whole);
    assert_eq!(game.walked.load(Ordering::Relaxed), walked, "the original was not read for any of them");
    // Neither copy is whole: the original again.
    std::fs::remove_file(&first).unwrap();
    std::fs::write(&second, damaged).unwrap();
    game.make(&parts()).unwrap();
    assert_eq!(game.walked.load(Ordering::Relaxed), walked + 1);
    assert!(std::fs::read(&first).unwrap() == whole && std::fs::read(&second).unwrap() == whole);
}

#[test]
fn a_changed_original_gets_another_rest_and_a_stop_keeps_what_is_written() {
    let game = Game::new();
    game.go.store(true, Ordering::Relaxed);
    assert_eq!(game.make(&parts()), Err(CANCELLED));
    assert_eq!(game.pending().len(), 2);
    game.go.store(false, Ordering::Relaxed);
    game.make(&parts()).unwrap();
    let mut other = game.archive.clone();
    other.extend([7; 0x1000]);
    std::fs::write(game.title().join("pack/world.rpf"), &other).unwrap();
    assert_eq!(game.pending().iter().map(|o| o.relative.as_str()).collect::<Vec<_>>(), ["pack\\world.rpf"], "the other one stays as it is");
    let most = [Part::Plain { offset: 0, bytes: other.len() as u64 }];
    assert_eq!(game.make(&most).unwrap(), Made { rests: 0, whole: 1, bytes: (128 + "pack\\world.rpf".len()) as u64 }, "most of it would be kept: the title needs the file");
    assert!(game.pending().is_empty(), "which is known at the next start");
    let copies = game.copies();
    std::fs::remove_file(game.title().join("pack/world.rpf")).unwrap();
    game.make(&parts()).unwrap();
    assert!(copies.iter().all(|c| c.is_file()), "the rest of a file that is gone stays");
}

#[test]
fn an_original_that_is_cut_while_it_is_read_leaves_no_rest() {
    let game = Game::new();
    let path = game.title().join("pack/world.rpf");
    let originals = game.pending();
    let index = |_: &File, _: u64, each: &mut dyn FnMut(Part)| {
        parts().into_iter().for_each(each);
        std::fs::write(&path, noise(0x4000)).unwrap();
        Ok(())
    };
    assert_eq!(make_with(game.dir.path(), &game.title(), &originals, &index, 2, &game.go, &|_, _, _, _, _| {}), Err(CHANGED));
    assert!(!originals[0].copies(game.dir.path()).iter().any(|c| c.exists()));
}

#[test]
fn ranges_are_whole_units_and_touching_ones_are_one() {
    let size = 1000;
    assert_eq!(merged(vec![(500, 510), (0, 5), (16, 17), (300, 300), (490, 505), (990, 1200), (1100, 1200)], size), [(0, 32), (480, 512), (976, 1000)]);
    for r in [(0, 32), (480, 512), (976, 1000)] {
        assert_eq!(range(word(r).unwrap(), size), r);
    }
    assert_eq!(word((0, 16 << LENGTH)), Err(make::SHAPE));
    assert_eq!(word((16 << (64 - LENGTH), (16 << (64 - LENGTH)) + 16)), Err(make::SHAPE));
}

#[test]
fn near_places_are_one_read_and_long_ones_several() {
    let m = MIB as u64;
    let reads = in_reads([(0, 16), (m / 2, m / 2 + 16), (2 * m, 2 * m + 16), (3 * m, 12 * m)].into_iter());
    assert_eq!(reads, [vec![(0, 16), (m / 2, m / 2 + 16)], vec![(2 * m, 2 * m + 16)], vec![(3 * m, 7 * m)], vec![(7 * m, 11 * m)], vec![(11 * m, 12 * m)]]);
}
