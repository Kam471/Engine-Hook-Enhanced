use std::os::windows::fs::FileExt;

use enginehook_cache::Key;

use super::super::convert::{Report, Target, convert_pieces, target};
use super::super::facts::tests::{archive, two};
use super::*;

/// The DirectStorage runtime the build script found.
const DLL_DIR: &str = env!("DSTORAGE_TEST_DIR");
static GO: AtomicBool = AtomicBool::new(false);

/// Three archives, the pieces of each, and the store their conversion fills: facts,
/// and every codec.
struct Game {
    dir: tempfile::TempDir,
    archives: Vec<Archive>,
    pieces: Vec<Vec<Located>>,
    types: FileTypes,
}

fn noise(len: usize) -> Vec<u8> {
    let mixed = |x: u32| (x ^ (x >> 15)).wrapping_mul(0x85EB_CA6B);
    (0..len as u32).map(|i| (mixed(i.wrapping_mul(0x9E37_79B9)) >> 24) as u8).collect()
}

fn text(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i / 7) as u8).collect()
}

impl Game {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (objects, gpu, cuts) = two();
        let mut game = Self { dir, archives: Vec::new(), pieces: Vec::new(), types: FileTypes { offset: 0, cpu: vec![0x49], facts: vec![0x0F] } };
        for (file_type, objects, gpu, cuts) in [
            (0x0F, objects, gpu, cuts.to_vec()),
            (0x22, noise(0x3000), text(0x2_0000), vec![0x1_0000]),
            (0x49, text(0x3000), text(0x2_0000), vec![0x8000, 0x1_0000]),
        ] {
            let relative = format!("{file_type}.rpf");
            let path = game.dir.path().join(&relative);
            let mut pieces = archive(&path, &objects, &gpu, &cuts);
            for resource in pieces.iter_mut().filter_map(|l| l.resource.as_mut()) {
                resource.file_type = file_type;
            }
            game.archives.push(Archive { path, relative, identity: u64::from(file_type) });
            game.pieces.push(pieces);
        }
        let store = game.open();
        for (archive, pieces) in game.archives.iter().zip(&game.pieces) {
            let file = std::fs::File::open(&archive.path).unwrap();
            let todo: Vec<Located> = pieces.iter().filter(|l| [Target::Cpu, Target::Gpu].contains(&target(l, &game.types))).copied().collect();
            convert_pieces(&store, &file, archive, &game.types, (0, 1), &todo, 1, &GO, &mut Report::default(), &|_, _, _, _, _| {}).unwrap();
            let packed: Vec<Vec<Located>> = if archive.identity == 0x0F { vec![pieces.clone()] } else { Vec::new() };
            facts::convert(&store, &file, archive.identity, archive.owner(), &packed, 1, &GO, &|_, _| {}).unwrap();
        }
        store.finish().unwrap();
        drop(store);
        game
    }

    fn open(&self) -> AssetStore {
        AssetStore::open_write(self.dir.path(), STORE_KIND, &identity()).unwrap()
    }

    /// The key of piece `at` of archive `of`.
    fn key(&self, of: usize, at: usize) -> Key {
        piece_key(self.archives[of].identity, &self.pieces[of][at])
    }

    fn put(&self, key: Key, kind: u8, raw_len: u32, entry: Vec<u8>) {
        let store = self.open();
        store.put_replace_wait(enginehook_cache::Owner::NONE, key, kind, raw_len, entry).unwrap();
        store.finish().unwrap();
    }

    /// What a sample finds after the manifests are lost.
    fn sampled(&self, cancel: &AtomicBool) -> Result<Sample, Refusal> {
        let folder = self.open().dir().to_owned();
        for name in ["cache.toml", "cache.toml.copy"] {
            std::fs::remove_file(folder.join(name)).unwrap();
        }
        let found = Unnamed::find(self.dir.path(), STORE_KIND, &identity()).unwrap().unwrap();
        let store = AssetStore::open_unnamed(&found).unwrap();
        let index = |archive: &Archive, each: &mut dyn FnMut(Located)| {
            let at = self.archives.iter().position(|a| a == archive).unwrap();
            self.pieces[at].iter().for_each(|l| each(*l));
            Ok(())
        };
        let sample = sample(&store, &self.archives, &self.types, &index, Path::new(DLL_DIR), cancel, &|_, _, _, _, _| {});
        drop(store);
        found.name(false).unwrap();
        sample
    }
}

/// The objects of three archives, two pieces for the GPU, three for the CPU, one
/// resource of facts.
const ALL: usize = 3 + 2 + 3 + 1;

#[test]
fn a_store_of_this_version_equals_the_game() {
    let game = Game::new();
    let store = game.open();
    let kinds: std::collections::BTreeSet<u8> = (0..3).flat_map(|of| (0..game.pieces[of].len()).map(move |at| (of, at))).filter_map(|(of, at)| store.get(game.key(of, at))).map(|place| place.kind).collect();
    assert_eq!(kinds.into_iter().collect::<Vec<_>>(), [KIND_RAW, KIND_LZ4, KIND_GPU_BLOCKS], "every codec is in the sample");
    drop(store);
    assert_eq!(game.sampled(&GO), Ok(Sample { same: ALL, ..Sample::default() }));
    // A conversion that was cut: what is there is asked, what is not says nothing.
    let store = game.open();
    for key in [game.key(1, 1), game.key(2, 0), facts_key(0x0F)] {
        store.drop_wait(key).unwrap();
    }
    store.finish().unwrap();
    drop(store);
    assert_eq!(game.sampled(&GO), Ok(Sample { same: ALL - 3, ..Sample::default() }));
    assert_eq!(game.sampled(&AtomicBool::new(true)), Err(CANCELLED));
}

/// A piece the card unpacks, of a store of the version before, is this version's too.
#[test]
fn a_piece_in_gdeflate_equals_the_game() {
    let game = Game::new();
    let gpu = (0..game.pieces[1].len()).find(|&at| target(&game.pieces[1][at], &game.types) == Target::Gpu).unwrap();
    let (key, len) = (game.key(1, gpu), game.pieces[1][gpu].piece.destination);
    let mut raw = Vec::new();
    {
        let (store, mut entry) = (game.open(), Vec::new());
        store.read_stored(key, &mut entry).unwrap().unwrap();
        decode_blocks(&entry, len as usize, &mut raw).unwrap();
    }
    let packed = |raw: &[u8]| {
        let mut out = Vec::new();
        gdeflate_of(&mut None, Path::new(DLL_DIR)).unwrap().compress(raw, &mut out).unwrap();
        out
    };
    game.put(key, KIND_GDEFLATE, len, packed(&raw));
    assert_eq!(game.sampled(&GO), Ok(Sample { same: ALL, ..Sample::default() }));
    game.put(key, KIND_GDEFLATE, len, packed(&noise(len as usize)));
    assert_eq!(game.sampled(&GO).map(|s| s.other), Ok(Some(OTHER_BYTES)));
}

/// One entry another version wrote is enough, under a key that did not change.
#[test]
fn an_entry_of_another_version_is_found_out() {
    let game = Game::new();
    let size = |of: usize, at: usize| game.pieces[of][at].piece.destination;
    let (packed, facts) = {
        let store = game.open();
        let entry = |key: Key| {
            let mut entry = Vec::new();
            let place = store.read_stored(key, &mut entry).unwrap().unwrap();
            (place.kind, place.raw_len, entry)
        };
        (entry(game.key(1, 1)), entry(facts_key(0x0F)))
    };
    let mut other_facts = facts.2.clone();
    *other_facts.last_mut().unwrap() ^= 1;
    for (what, key, was, kind, raw_len, entry, why) in [
        ("the marker of a zlib read", game.key(1, 1), &packed, 3, size(1, 1), vec![0; 16], ANOTHER_KIND),
        ("other bytes", game.key(1, 1), &packed, KIND_RAW, size(1, 1), noise(size(1, 1) as usize), OTHER_BYTES),
        ("another size", game.key(1, 1), &packed, KIND_RAW, 16, vec![0; 16], OTHER_BYTES),
        ("no stream of its codec", game.key(1, 1), &packed, KIND_GDEFLATE, size(1, 1), vec![0xFF; 64], OTHER_BYTES),
        ("no unit of blocks", game.key(1, 1), &packed, KIND_GPU_BLOCKS, size(1, 1), vec![0xFF; 64], OTHER_BYTES),
        ("no block of its codec", game.key(1, 1), &packed, KIND_LZ4, size(1, 1), vec![0xFF; 64], OTHER_BYTES),
        ("facts of another kind", facts_key(0x0F), &facts, KIND_RAW, facts.1, facts.2.clone(), OTHER_FACTS),
        ("other facts", facts_key(0x0F), &facts, KIND_FACTS, facts.1, other_facts, OTHER_FACTS),
        ("no facts", facts_key(0x0F), &facts, KIND_FACTS, 16, vec![0; 16], OTHER_FACTS),
    ] {
        game.put(key, kind, raw_len, entry);
        assert_eq!(game.sampled(&GO).map(|s| s.other), Ok(Some(why)), "{what}");
        game.put(key, was.0, was.1, was.2.clone());
    }
    assert_eq!(game.sampled(&GO), Ok(Sample { same: ALL, ..Sample::default() }), "each was put back");
}

#[test]
fn damage_is_no_other_version() {
    let game = Game::new();
    let (data, place) = {
        let store = game.open();
        (store.data_path(), store.get(game.key(2, 1)).unwrap())
    };
    let flip = |path: &Path, at: u64| {
        let file = std::fs::OpenOptions::new().read(true).write(true).open(path).unwrap();
        let mut byte = [0];
        file.seek_read(&mut byte, at).unwrap();
        file.seek_write(&[!byte[0]], at).unwrap();
    };
    flip(&data, place.offset + 3);
    assert_eq!(game.sampled(&GO), Ok(Sample { same: ALL - 1, damaged: 1, ..Sample::default() }));
    // The first byte of a zlib stream of the game.
    flip(&game.archives[2].path, game.pieces[2][2].offset);
    assert_eq!(game.sampled(&GO), Ok(Sample { same: ALL - 2, damaged: 1, unpacked_not: 1, other: None }));
    std::fs::remove_file(&game.archives[1].path).unwrap();
    assert_eq!(game.sampled(&GO), Err(ARCHIVE_IO), "a file that cannot be read says nothing of the store");
}
