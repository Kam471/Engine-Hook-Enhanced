use std::collections::HashSet;
use std::io::{Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use enginehook_cache::blocks::decode_blocks;
use enginehook_cache::{Key, Owner};

use super::*;

/// In the place of GDeflate: every byte turned over; a unit that begins with
/// [`BROKEN`] does not unpack.
struct Turned;

const BROKEN: u8 = 0;
const NO: Refusal = Refusal::new("test-no");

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
        if stored[0] == BROKEN { Err(NO) } else { self.compress(stored, out) }
    }
}

fn raw(n: u32) -> Vec<u8> {
    (0..3000 + n * 100).map(|i| (i / 7 + n) as u8 & 0x3F).collect()
}

fn key(n: u32) -> Key {
    Key::from_content([n as u8 + 1; 16])
}

const UNITS: u32 = 60;

struct Pc(tempfile::TempDir);

impl Pc {
    /// Two finished stores with their stamps, as earlier versions left them.
    fn new() -> Self {
        let pc = Self(tempfile::tempdir().unwrap());
        for (kind, identity, packed, other) in [
            (stamp::STORE_KIND, Identity { producer_version: "texture-units-2".into(), ..stored::identity() }, stored::KIND_TEXTURE_MIPS, stored::KIND_TEXTURE_MIPS),
            (pieces::STORE_KIND, Identity { producer_version: "rpf9-pieces-2".into(), ..pieces::identity() }, pieces::KIND_GDEFLATE, pieces::KIND_RAW),
        ] {
            let store = AssetStore::open_write(pc.root(), kind, &identity).unwrap();
            for n in 0..UNITS {
                let raw = raw(n);
                let mut bytes = Vec::new();
                Turned.compress(&raw, &mut bytes).unwrap();
                // Every fourth unit of the world is one the CPU reads.
                let kind = if n % 4 == 0 { other } else { packed };
                store.put_replace_wait(Owner::of("one", 1), key(n), kind, raw.len() as u32, bytes).unwrap();
            }
            store.finish().unwrap();
            std::fs::write(store.dir().join("complete.stamp"), "version of a test\n").unwrap();
        }
        pc
    }

    fn root(&self) -> &Path {
        self.0.path()
    }

    fn stamp(&self, kind: &str) -> PathBuf {
        self.root().join(kind).join("complete.stamp")
    }

    /// Writes over the stored bytes of `n`.
    fn spoil(&self, kind: &str, n: u32, with: &[u8]) {
        let at = AssetStore::open_inspect(&self.root().join(kind)).unwrap().get(key(n)).unwrap().offset;
        let mut data = std::fs::OpenOptions::new().write(true).open(self.root().join(kind).join("store.data")).unwrap();
        data.seek(SeekFrom::Start(at)).unwrap();
        data.write_all(with).unwrap();
    }

    fn run(&self, stop: &AtomicBool, progress: &(dyn Fn(u64, u64) + Sync)) -> Repacked {
        self.run_on(3, stop, progress)
    }

    fn run_on(&self, threads: usize, stop: &AtomicBool, progress: &(dyn Fn(u64, u64) + Sync)) -> Repacked {
        let how = How { threads, codec: &|| Ok(Box::new(Turned)), stop, progress, opening: &|_, _| {} };
        repack(self.root(), &how).unwrap()
    }

    /// Every unit reads back in play; how many of `kind` are of `packed`.
    fn check(&self, store: &str, identity: &Identity, packed: u8) -> usize {
        assert!(AssetStore::finished(self.root(), store, identity));
        let open = AssetStore::open_read(self.root(), store, identity).unwrap();
        assert_eq!(open.len(), UNITS as usize, "no unit is lost or there twice");
        let (mut unit, mut out, mut count) = (Vec::new(), Vec::new(), 0);
        for n in 0..UNITS {
            let place = open.read_stored(key(n), &mut unit).unwrap().unwrap();
            if place.kind == packed {
                decode_blocks(&unit, place.raw_len as usize, &mut out).unwrap();
                count += 1;
            } else {
                out.clear();
                Turned.compress(&unit, &mut out).unwrap();
            }
            assert!(out == raw(n), "unit {n}");
        }
        count
    }

    fn packed(&self) -> (usize, usize) {
        (self.check(stamp::STORE_KIND, &stored::identity(), stored::KIND_TEXTURE_MIPS_BLOCKS), self.check(pieces::STORE_KIND, &pieces::identity(), pieces::KIND_GPU_BLOCKS))
    }
}

const TEXTURES: usize = UNITS as usize;
const WORLD: usize = UNITS as usize * 3 / 4;

#[test]
fn both_stores_are_packed_again_and_keep_what_the_cpu_reads_and_their_stamps() {
    let pc = Pc::new();
    // Before the stores pass to this version too.
    let before = left(pc.root()).unwrap();
    assert_eq!((before.textures.entries, before.world.entries), (TEXTURES as u64, WORLD as u64));
    let (most, of) = (AtomicU64::new(0), AtomicU64::new(0));
    let done = pc.run(&AtomicBool::new(false), &|now, total| {
        most.fetch_max(now, Ordering::Relaxed);
        of.store(total, Ordering::Relaxed);
    });
    assert_eq!((done.ended, done.textures.entries, done.world.entries), (None, TEXTURES as u64, WORLD as u64));
    assert_eq!((most.into_inner(), of.into_inner()), (before.raw(), before.raw()));
    assert_eq!(pc.packed(), (TEXTURES, WORLD));
    assert!(left(pc.root()).unwrap().is_empty());
    assert!(pc.stamp(stamp::STORE_KIND).exists() && pc.stamp(pieces::STORE_KIND).exists());
    assert_eq!(pc.run(&AtomicBool::new(false), &|_, _| {}), Repacked::default());
}

/// Asks for a stop once `most` units are done, and says when that was.
///
/// A unit is known by the bytes behind it, which no two share: a store tells its beginning
/// too, with the bytes behind the store before, and that is no unit. The count and the stop
/// are one step, so a worker held up between them lets nobody run on.
fn stop_after(most: usize, stop: &AtomicBool) -> impl Fn(u64, u64) + Sync {
    let seen = Mutex::new(HashSet::new());
    move |now, _| {
        let mut seen = seen.lock().unwrap();
        if now > 0 && seen.insert(now) && seen.len() >= most {
            stop.store(true, Ordering::Relaxed);
        }
    }
}

/// Stopped in the first store, at its last unit and in the second: play opens both each
/// time, and exactly the units the pass says are done are packed again. After the stop a
/// worker finishes the unit in its hand and takes no other.
#[test]
fn it_stops_at_any_moment_and_goes_on() {
    for threads in [1, 3] {
        let pc = Pc::new();
        let mut before = 0;
        for upto in [5, 6, TEXTURES - 1, TEXTURES, TEXTURES + 1, TEXTURES + 20] {
            let Some(most) = upto.checked_sub(before).filter(|&most| most > 0) else { continue };
            let stop = AtomicBool::new(false);
            let done = pc.run_on(threads, &stop, &stop_after(most, &stop));
            assert_eq!(done.ended, Some(STOPPED));
            let (textures, world) = pc.packed();
            let now = textures + world;
            assert!((most..most + threads).contains(&(now - before)), "{} of {most} on {threads}", now - before);
            assert_eq!((done.textures.entries + done.world.entries) as usize, now - before);
            assert!(world == 0 || textures == TEXTURES, "the world comes after the textures");
            before = now;
        }
        assert!(before > TEXTURES && before < TEXTURES + WORLD);
        let rest = pc.run_on(threads, &AtomicBool::new(false), &|_, _| {});
        assert_eq!((rest.ended, (rest.textures.entries + rest.world.entries) as usize), (None, TEXTURES + WORLD - before));
        assert_eq!(pc.packed(), (TEXTURES, WORLD));
    }
}

/// The conversion makes a damaged unit again: the stamp of its store goes, not the other.
#[test]
fn a_damaged_unit_takes_the_stamp_of_its_store_with_it() {
    let pc = Pc::new();
    pc.spoil(stamp::STORE_KIND, 7, b"spoiled");
    let done = pc.run(&AtomicBool::new(false), &|_, _| {});
    assert_eq!((done.ended, done.textures.damaged, done.world.damaged), (None, 1, 0));
    assert!(!pc.stamp(stamp::STORE_KIND).exists() && pc.stamp(pieces::STORE_KIND).exists());
    let store = AssetStore::open_read(pc.root(), stamp::STORE_KIND, &stored::identity()).unwrap();
    assert!(store.get(key(7)).is_none() && store.len() == TEXTURES - 1);
}

/// A unit that its checksum calls whole stays when it does not unpack.
#[test]
fn a_unit_that_does_not_unpack_ends_the_pass_and_stays() {
    let pc = Pc::new();
    let identity = Identity { producer_version: "rpf9-pieces-2".into(), ..pieces::identity() };
    let store = AssetStore::open_write(pc.root(), pieces::STORE_KIND, &identity).unwrap();
    let bad = Key::from_content([200; 16]);
    store.put_wait(bad, pieces::KIND_GDEFLATE, 4, vec![BROKEN; 4]).unwrap();
    store.finish().unwrap();
    drop(store);
    assert_eq!(pc.run(&AtomicBool::new(false), &|_, _| {}).ended, Some(NOT_UNPACKED));
    assert!(pc.stamp(pieces::STORE_KIND).exists());
    let store = AssetStore::open_read(pc.root(), pieces::STORE_KIND, &pieces::identity()).unwrap();
    assert_eq!(store.get(bad).map(|p| p.kind), Some(pieces::KIND_GDEFLATE));
}

/// The world is written after the textures have grown.
#[test]
fn the_room_is_for_both_stores() {
    const GIB: u64 = 1 << 30;
    let of = |stored| Tally { entries: 1000, stored, raw: 2 * stored, all: 1000, stamped: true };
    let both = Left { textures: of(60 * GIB), world: of(56 * GIB) };
    let world = Left { world: both.world, ..Left::default() };
    assert_eq!(both.needs() - world.needs(), both.textures.grows(TEXTURES_BECOME));
    assert!((8..30).contains(&(both.needs() / GIB)), "{}", both.needs() / GIB);
    assert_eq!(Left::default().needs(), 0);
}
