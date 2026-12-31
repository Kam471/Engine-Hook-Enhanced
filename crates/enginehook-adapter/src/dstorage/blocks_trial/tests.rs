use enginehook_cache::blocks::BLOCK;
use enginehook_telemetry::reload::Event;

use super::*;
use crate::dstorage::textures::stream::tests::{BC1_1024, BC7_TALL};

/// In the place of GDeflate: every byte turned over.
struct Turned;

impl Codec for Turned {
    fn id(&self) -> u8 {
        1
    }

    fn compress(&self, raw: &[u8], out: &mut Vec<u8>) -> Result<(), Refusal> {
        out.extend(raw.iter().map(|b| !b));
        Ok(())
    }

    fn decompress_cpu(&self, stored: &[u8], raw_len: usize, out: &mut Vec<u8>) -> Result<(), Refusal> {
        assert_eq!(stored.len(), raw_len);
        self.compress(stored, out)
    }
}

#[test]
fn the_limit_is_of_the_unpacked_size_and_includes_it() {
    assert!(!within(1, 0));
    assert!(within(256 << 10, 256) && !within((256 << 10) + 1, 256));
    assert!(within(u32::MAX, enginehook_telemetry::ab::ALL));
}

fn image(seed: usize, len: usize) -> Vec<u8> {
    (0..len).map(|i| ((i * 31 + seed * 7) ^ (i >> 7)) as u8).collect()
}

fn trace(loads: &[(u64, u64, u32, u32)]) -> Vec<u8> {
    let mut out = reload::MAGIC.to_vec();
    out.extend_from_slice(&1000u64.to_le_bytes());
    out.extend_from_slice(&(reload::BYTES as u64).to_le_bytes());
    let mut record = |event: Event| event.encode(5).iter().for_each(|w| out.extend_from_slice(&w.to_le_bytes()));
    record(Event::new(Op::Frame));
    for &(file, offset, stored, raw) in loads {
        record(Event { what: reload::content(file, offset), a: stored.into(), b: raw.into(), ..Event::new(Op::Load) });
    }
    out
}

/// A game's folder, two stores under `assets` with the units `(key, bytes)`, and what
/// a run over them needs.
struct Pc {
    dir: tempfile::TempDir,
    gdeflate: Vec<Box<dyn Codec>>,
}

impl Pc {
    fn new(units: &[(Key, Vec<u8>)]) -> Self {
        let dir = tempfile::tempdir().unwrap();
        walk::tests::write_store(&dir.path().join("game"), &[BC1_1024, BC7_TALL]);
        for (name, old, identity) in [(stamp::STORE_KIND, stored::KIND_TEXTURE_MIPS, stored::identity()), (pieces::STORE_KIND, pieces::KIND_GDEFLATE, pieces::identity())] {
            let store = AssetStore::open_write(&dir.path().join("assets"), name, &identity).unwrap();
            for (key, raw) in units {
                let mut packed = Vec::new();
                Turned.compress(raw, &mut packed).unwrap();
                store.put_wait(*key, old, raw.len() as u32, packed).unwrap();
            }
            store.finish().unwrap();
        }
        Self { dir, gdeflate: vec![Box::new(Turned), Box::new(Turned), Box::new(Turned)] }
    }

    fn at(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// A run on the trace `loads`, or on everything, into the folder `out`.
    fn run(&self, loads: Option<&[(u64, u64, u32, u32)]>, out: &str) -> Result<Made, Refusal> {
        let path = self.at("trace.bin");
        std::fs::write(&path, trace(loads.unwrap_or_default())).unwrap();
        let (assets, game, out) = (self.at("assets"), self.at("game"), self.at(out));
        make(&Work { trace: loads.map(|_| path.as_path()), assets: &assets, game: &game, out: &out, gdeflate: &self.gdeflate }, &|_, _, _| ())
    }

    /// The unit `key` in the trial's folder: its order and its bytes.
    fn written(&self, of: Of, key: Key) -> Option<(Order, Vec<u8>)> {
        let (name, kind, _) = kinds(of);
        assert!(AssetStore::finished(&self.at(DIR), name, &identity()));
        let store = AssetStore::open_read(&self.at(DIR), name, &identity()).unwrap();
        let mut unit = Vec::new();
        let place = store.read_stored(key, &mut unit).unwrap()?;
        let (blocks, mut room) = (Blocks::of(&unit).unwrap(), vec![0; BLOCK]);
        assert_eq!((place.kind, place.raw_len as usize), (kind, blocks.raw_len()));
        let mut raw = vec![0; blocks.raw_len()];
        (0..blocks.count()).for_each(|at| blocks.unpack(at, &mut room, &mut raw[blocks.raw(at)]).unwrap());
        Some((blocks.order(), raw))
    }
}

/// From two stores and a trace to a folder that holds the loaded units alone,
/// under their keys, in blocks; a second trace adds its own.
#[test]
fn the_folder_holds_the_units_the_flight_loaded() {
    let key = |i: usize| Key::from_content([i as u8 + 1; 16]);
    let sizes = [100, 5000, BLOCK + 1, 3 * BLOCK];
    let units: Vec<_> = sizes.iter().enumerate().map(|(i, &len)| (key(i), image(i, len))).collect();
    let pc = Pc::new(&units);
    let textures = AssetStore::open_inspect(&pc.at("assets").join(stamp::STORE_KIND)).unwrap();
    let load = |i: usize| textures.get(key(i)).map(|p| (1, p.offset, p.stored_len, p.raw_len)).unwrap();
    // Every unit but the second, one of them twice, and one of no store.
    let made = pc.run(Some(&[load(0), load(2), load(3), load(2), (1, 1 << 40, 7, 9)]), DIR).unwrap();
    assert_eq!((made.asked, made.textures.units, made.textures.now, made.textures.raw), (Some(4), 3, 3, (100 + 4 * BLOCK + 1) as u64));
    // The second store holds the same units at the same places.
    assert_eq!(made.world.units, 3);
    for of in [Of::Textures, Of::World] {
        assert_eq!(pc.written(of, key(1)), None);
        for i in [0, 2, 3] {
            assert!(pc.written(of, key(i)).unwrap().1 == units[i].1, "unit {i}");
        }
    }
    let again = pc.run(Some(&[load(0), load(1)]), DIR).unwrap();
    assert_eq!((again.textures.units, again.textures.now), (2, 1), "only the unit that lacked");
    let all = pc.run(None, DIR).unwrap();
    assert_eq!((all.asked, all.textures.units, all.textures.now, all.world.now), (None, 4, 0, 0));
    assert!((0..4).all(|i| pc.written(Of::World, key(i)).unwrap().1 == units[i].1));
}

/// Only what the game says is BC1 is tried in that order, and only the world's units
/// in the other.
#[test]
fn the_order_goes_with_what_the_unit_is() {
    let game = tempfile::tempdir().unwrap();
    walk::tests::write_store(game.path(), &[BC1_1024, BC7_TALL]);
    let stores = walk::stores(game.path()).unwrap();
    let walked = Walked::open(game.path(), &stores[0]).unwrap();
    let of_page = |page| walked.records(page).unwrap().0[0].units[0].key;
    assert_ne!(of_page(0), of_page(1));
    let bc1 = bc1_units(game.path(), 2).unwrap();
    assert!(bc1.contains(&of_page(0)) && !bc1.contains(&of_page(1)));

    let noise = |i: usize| ((i as u32).wrapping_mul(0x9E37_79B9) >> 24) as u8;
    let colours: Vec<u8> = (0..60_001).map(|i| if i % 8 < 4 { (i % 8 + (i >> 9)) as u8 } else { noise(i) }).collect();
    let plain = Key::from_content([9; 16]);
    let pc = Pc::new(&[(plain, colours.clone())]);
    let bc1 = bc1_units(&pc.at("game"), 2).unwrap();
    // The archive's identity, and so the keys, are of that folder's file.
    let one = *bc1.iter().next().unwrap();
    let store = AssetStore::open_write(&pc.at("assets"), stamp::STORE_KIND, &stored::identity()).unwrap();
    let mut packed = Vec::new();
    Turned.compress(&colours, &mut packed).unwrap();
    store.put_wait(one, stored::KIND_TEXTURE_MIPS, colours.len() as u32, packed).unwrap();
    store.finish().unwrap();
    drop(store);
    let made = pc.run(None, DIR).unwrap();
    assert_eq!((made.textures.units, made.textures.reordered), (2, 1));
    assert!(pc.written(Of::Textures, one) == Some((Order::Halves8, colours.clone())));
    assert!(pc.written(Of::Textures, plain) == Some((Order::Plain, colours)));
}

/// A folder of another name, or within the stores, is not written.
#[test]
fn only_a_folder_of_the_trial_is_written() {
    let pc = Pc::new(&[]);
    for out in ["assets", "other", "assets/blocks-trial"] {
        assert_eq!(pc.run(None, out), Err(NOT_OURS), "{out}");
    }
    assert!(!pc.at("other").exists() && !pc.at("assets").join(DIR).exists());
}

#[test]
fn another_file_is_no_trace() {
    assert_eq!(units(b"short"), Err(TRACE));
    let mut other = trace(&[]);
    other[0] ^= 1;
    assert_eq!(units(&other), Err(TRACE));
}
