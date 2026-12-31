use std::path::PathBuf;

use enginehook_cache::Key;
use enginehook_d3d12::workers::Pool;

use super::super::walk::tests::{PAIRS, write_store};
use super::*;
use crate::dstorage::settle::ORIGINALS_MISSING;

/// The DirectStorage runtime the build script found.
const DLL_DIR: &str = env!("DSTORAGE_TEST_DIR");
static GO: AtomicBool = AtomicBool::new(false);
const QUIET: Progress = &|_, _, _, _, _| {};

fn bytes(len: usize, seed: u32) -> Vec<u8> {
    (0..len as u32).map(|i| ((i >> 6).wrapping_mul(0x9E37_79B9 ^ seed) >> 13) as u8).collect()
}

/// A game of one `.ttpf` store, and the folder of a finished conversion of it.
pub(in crate::dstorage::texture_store) struct Game {
    title: tempfile::TempDir,
    pub ttpf: PathBuf,
    pub converted: tempfile::TempDir,
}

impl Game {
    pub fn new() -> Self {
        let title = tempfile::tempdir().unwrap();
        let ttpf = write_store(title.path(), &PAIRS);
        let head = std::fs::read(&ttpf).unwrap();
        let walked = Walked::open(title.path(), &ttpf).unwrap();
        let end = (0..PAIRS.len()).flat_map(|p| walked.records(p).unwrap().0).flat_map(|l| l.reads).map(|r| r.id.offset + u64::from(r.id.source_size)).max().unwrap();
        drop(walked);
        let mut whole = bytes(end as usize, 0);
        whole[..head.len()].copy_from_slice(&head);
        std::fs::write(&ttpf, whole).unwrap();
        let game = Self { title, ttpf, converted: tempfile::tempdir().unwrap() };
        let report = game.convert(&GO).unwrap();
        assert!(report.walk.refused.is_empty() && report.walk.converted >= PAIRS.len(), "{:?}", report.walk.refused);
        game
    }

    pub fn convert(&self, cancel: &AtomicBool) -> Result<prewarm::Report, Refusal> {
        let device = enginehook_contract::test_card::warp().device();
        let pool = Pool::start(2, 2, "test-settle").unwrap();
        let report = prewarm::prewarm(Some(&device), &pool, self.converted.path(), "img", self.title.path(), &[], cancel, QUIET);
        pool.shutdown();
        report
    }

    pub fn open(&self) -> AssetStore {
        AssetStore::open_write(self.converted.path(), STORE_KIND, &identity()).unwrap()
    }

    /// A copy of the conversion that `change` was made to and that lost its manifests.
    fn lost(&self, change: &dyn Fn(&AssetStore, Vec<Key>)) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        let to = root.path().join(STORE_KIND);
        std::fs::create_dir(&to).unwrap();
        for file in std::fs::read_dir(self.converted.path().join(STORE_KIND)).unwrap() {
            let file = file.unwrap();
            std::fs::copy(file.path(), to.join(file.file_name())).unwrap();
        }
        let keys: Vec<Key> = AssetStore::open_inspect(&to).unwrap().entries().unwrap().map(|(key, _)| key).collect();
        let store = AssetStore::open_write(root.path(), STORE_KIND, &identity()).unwrap();
        change(&store, keys);
        store.finish().unwrap();
        drop(store);
        for name in ["cache.toml", "cache.toml.copy"] {
            std::fs::remove_file(to.join(name)).unwrap();
        }
        root
    }

    fn settle(&self, root: &Path, missing: &[String]) -> Result<Settled, Refusal> {
        let device = enginehook_contract::test_card::warp().device();
        settle(&device, root, self.title.path(), Path::new(DLL_DIR), missing, &GO, QUIET)
    }
}

/// How many entries an open finds.
pub(in crate::dstorage::texture_store) fn entries(root: &Path) -> Result<usize, Refusal> {
    AssetStore::open_write(root, STORE_KIND, &identity()).map(|store| store.len())
}

#[test]
fn a_store_that_says_nothing_is_settled_by_the_game_s_files() {
    let game = Game::new();
    let all = entries(game.converted.path()).unwrap();
    assert_eq!(game.settle(game.converted.path(), &[]), Ok(Settled::Known));

    let ours = game.lost(&|_, _| ());
    assert_eq!(entries(ours.path()), Err(enginehook_cache::CACHE_IDENTITY_LOST));
    assert_eq!(game.settle(ours.path(), &["levels.rpf".to_owned()]), Ok(Settled::Ours), "what is there proves it");
    assert_eq!((entries(ours.path()), game.settle(ours.path(), &[])), (Ok(all), Ok(Settled::Known)));

    let cut = game.lost(&|store, keys| keys[1..].iter().for_each(|key| store.drop_wait(*key).unwrap()));
    assert_eq!((game.settle(cut.path(), &[]), entries(cut.path())), (Ok(Settled::Ours), Ok(1)), "one entry of a cut conversion is enough");

    let another = |store: &AssetStore, keys: Vec<Key>| {
        keys.iter().for_each(|key| store.drop_wait(*key).unwrap());
        store.put_wait(Key::from_content([7; 16]), KIND_TEXTURE_MIPS, 4, vec![1; 4]).unwrap();
    };
    let missing = game.lost(&another);
    assert_eq!(game.settle(missing.path(), &["levels.rpf".to_owned()]), Err(ORIGINALS_MISSING));
    assert_eq!(entries(missing.path()), Err(enginehook_cache::CACHE_IDENTITY_LOST), "it was left as it was");
    let kind = |store: &AssetStore, keys: Vec<Key>| store.put_replace_wait(enginehook_cache::Owner::NONE, keys[0], u8::MAX, 4, vec![1; 4]).unwrap();
    let stream = |store: &AssetStore, keys: Vec<Key>| store.put_replace_wait(enginehook_cache::Owner::NONE, keys[0], KIND_TEXTURE_MIPS, 64, vec![0xFF; 64]).unwrap();
    let blocks = |store: &AssetStore, keys: Vec<Key>| store.put_replace_wait(enginehook_cache::Owner::NONE, keys[0], KIND_TEXTURE_MIPS_BLOCKS, 64, vec![0xFF; 64]).unwrap();
    let cases: [(&str, &dyn Fn(&AssetStore, Vec<Key>)); 4] = [("no unit of blocks", &blocks), ("keys of another version", &another), ("another kind", &kind), ("no stream of the codec", &stream)];
    for (what, change) in cases {
        let root = game.lost(change);
        assert_eq!((game.settle(root.path(), &[]), entries(root.path())), (Ok(Settled::Again), Ok(0)), "{what}");
        assert!(root.path().join(format!("{STORE_KIND}.evicted")).is_dir(), "{what}");
    }
}

/// Rewrites every unit of `store` as the version before wrote it, `changed` first.
pub(in crate::dstorage) fn in_gdeflate(store: &AssetStore, keys: Vec<Key>, changed: &dyn Fn(&mut Vec<u8>)) {
    let mut codec = None;
    let codec = gdeflate_of(&mut codec, Path::new(DLL_DIR)).unwrap();
    for key in keys {
        let (mut stored, mut raw) = (Vec::new(), Vec::new());
        let place = store.read_stored(key, &mut stored).unwrap().unwrap();
        assert_eq!(place.kind, KIND_TEXTURE_MIPS_BLOCKS, "what the conversion writes");
        decode_blocks(&stored, place.raw_len as usize, &mut raw).unwrap();
        changed(&mut raw);
        stored.clear();
        codec.compress(&raw, &mut stored).unwrap();
        store.put_replace_wait(enginehook_cache::Owner::NONE, key, KIND_TEXTURE_MIPS, place.raw_len, stored).unwrap();
    }
}

#[test]
fn a_store_in_gdeflate_is_settled_too() {
    let game = Game::new();
    let ours = game.lost(&|store, keys| in_gdeflate(store, keys, &|_| ()));
    assert_eq!(game.settle(ours.path(), &[]), Ok(Settled::Ours));
    let other = game.lost(&|store, keys| in_gdeflate(store, keys, &|raw| raw[0] ^= 1));
    assert_eq!(game.settle(other.path(), &[]), Ok(Settled::Again));
}

/// Entries of another making under today's keys: the game's file has other bytes,
/// and the name, size and time the keys are made of.
#[test]
fn other_pixels_under_the_same_keys_are_found_out() {
    let game = Game::new();
    let lost = game.lost(&|_, _| ());
    let written = std::fs::metadata(&game.ttpf).unwrap().modified().unwrap();
    let mut file = std::fs::read(&game.ttpf).unwrap();
    let from = 0x1100;
    let other = bytes(file.len() - from, 0x5555_5555);
    file[from..].copy_from_slice(&other);
    std::fs::write(&game.ttpf, file).unwrap();
    std::fs::OpenOptions::new().write(true).open(&game.ttpf).unwrap().set_modified(written).unwrap();
    assert_eq!((game.settle(lost.path(), &[]), entries(lost.path())), (Ok(Settled::Again), Ok(0)));
}

#[test]
fn the_pages_are_asked_in_steps_over_all_of_them() {
    for (len, most) in [(0, 8), (1, 8), (7, 8), (1000, 4096), (90_001, 4096)] {
        let mut asked: Vec<usize> = in_steps(len, most).collect();
        let first = asked.iter().take(32).copied().max();
        asked.sort_unstable();
        assert_eq!(asked, spread(len, most).collect::<Vec<_>>(), "{len}");
        assert!(len < 1000 || first.unwrap() >= len / 3, "{len}: the first ones reach far");
    }
}
