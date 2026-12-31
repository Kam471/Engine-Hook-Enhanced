//! The title-pools rows, the counts read from a pool, the lines and the stub.

use enginehook_seam::sitetable::{Field, SiteTable};

use super::marks::{Count, Mark, render};
use super::plan::{Form, Places, Row, decode, shape};
use super::{BAD_ROW, Pool, install};

const ROWS: &str = include_str!("../../sites/title-pools.toml");

fn fresh() -> SiteTable {
    SiteTable::parse(ROWS).unwrap()
}

fn rows(table: &SiteTable) -> Result<Vec<Row<'_>>, enginehook_contract::refusal::Refusal> {
    let rows = table.sites.iter().map(decode).collect::<Result<Vec<_>, _>>()?;
    shape(&rows).map(|()| rows)
}

fn set(table: &mut SiteTable, name: &str, key: &str, value: Field) {
    table.sites.iter_mut().find(|entry| entry.name == name).unwrap().fields.insert(key.into(), value);
}

#[test]
fn the_table_names_both_pools_and_their_counts() {
    let table = fresh();
    assert!(table.verify_sites().is_empty());
    let rows = rows(&table).unwrap();
    for (pool, pointer) in [(Pool::VehiclePoints, 0x98F_1478), (Pool::LoadedTextures, 0x98D_26A0)] {
        assert!(
            rows.iter()
                .any(|row| row.pool == pool && row.form == Form::Store { pointer, places_at: 0xC, used_at: 0x10 }),
            "{pool:?}"
        );
        assert!(rows.iter().any(|row| row.pool == pool && row.form == Form::Full && row.patches()));
    }
    for (pool, title, least, most) in [(Pool::VehiclePoints, 1_500, 3_000, 10_000), (Pool::LoadedTextures, 40_000, 60_000, 61_440)] {
        let form = Form::Count { lookup: 0x50C_EF40, places: Places { title, least, most } };
        assert!(rows.iter().any(|row| row.pool == pool && row.form == form && row.patches()), "{pool:?}");
    }
}

/// More places where the configuration has fewer, the configuration's own
/// where it has more, and none past what the title can index.
#[test]
fn a_larger_configured_count_stays() {
    let places = Places { title: 40_000, least: 60_000, most: 61_440 };
    for (configured, given) in [(1, Some(60_000)), (40_000, Some(60_000)), (61_000, Some(61_000)), (61_440, Some(61_440)), (61_441, None)] {
        assert_eq!(places.of(configured), given, "{configured}");
    }
    // The title's texture slots: 4,096 more than the places, 16-bit index.
    assert!(places.most + 4_096 <= 1 << 16);
    assert_eq!(super::counts::text(Pool::LoadedTextures, 40_000, 60_000), "title-pools: streamed textures in use 60000 places (configured 40000)");
}

#[test]
fn a_table_that_says_something_else_is_refused() {
    for name in fresh().sites.iter().map(|entry| entry.name.clone()) {
        let mut table = fresh();
        table.sites.retain(|entry| entry.name != name);
        assert_eq!(rows(&table).err(), Some(BAD_ROW), "without {name}");
    }
    for (name, key, value) in [
        ("points_store", "used_at", Field::Int(0xC)),
        ("points_store", "used_at", Field::Int(56)),
        ("points_store", "places_at", Field::Int(2)),
        ("points_store", "pool", Field::Str("another".into())),
        ("points_count", "places", Field::Int(1_500)),
        ("points_count", "title_places", Field::Int(0)),
        ("points_count", "most", Field::Int(2_999)),
        ("points_count", "lookup", Field::Int(0x50C_EF44)),
        ("textures_count", "pool", Field::Str("vehicle-points".into())),
        ("points_full", "pool", Field::Str("loaded-textures".into())),
        ("points_full", "form", Field::Str("pool-store".into())),
        ("textures_store", "form", Field::Str("pool-full".into())),
    ] {
        let mut table = fresh();
        set(&mut table, name, key, value);
        assert_eq!(rows(&table).err(), Some(BAD_ROW), "{name}.{key}");
    }
}

/// A pool as the title lays it out, as far as the two counts.
#[repr(C)]
struct TitlePool {
    base: u64,
    size: u32,
    places: u32,
    used: u32,
}

#[test]
fn the_highest_count_stays_and_a_nearly_full_pool_is_told_once() {
    let mark = Mark::new();
    assert_eq!(mark.read(), None, "not installed");
    let mut pool = TitlePool { base: 0, size: 16, places: 100, used: 7 };
    let mut pointer = 0usize;
    // SAFETY: both live on this test's stack to its end; every write goes
    // through the raw pointers the mark reads from.
    unsafe {
        let (pointer, pool) = (&raw mut pointer, &raw mut pool);
        mark.watch(pointer as usize, 0xC, 0x10);
        assert_eq!(mark.read(), None, "the title made no pool yet");
        pointer.write_volatile(pool as usize);
        assert_eq!(mark.read(), Some(Count { used: 7, places: 100 }));
        (*pool).used = 89;
        assert_eq!(mark.sample(Pool::LoadedTextures), None);
        (*pool).used = 90;
        let told = mark.sample(Pool::LoadedTextures).unwrap();
        assert!(told.contains("streamed textures in use, and 90 of 100 are taken") && told.contains("title-pool-full"), "{told}");
        (*pool).used = 95;
        assert_eq!(mark.sample(Pool::LoadedTextures), None, "told once");
        (*pool).used = 3;
        assert_eq!((mark.read(), mark.most()), (Some(Count { used: 3, places: 100 }), 95));
        // What a freed pool may hold is no count.
        (*pool).used = 101;
        assert_eq!((mark.read(), mark.most()), (None, 95));
        ((*pool).places, (*pool).used) = (0, 0);
        assert_eq!(mark.read(), None);
        // Nor is a pool whose memory is gone.
        pointer.write_volatile(0x10);
        assert_eq!((mark.read(), mark.most()), (None, 95));
    }
}

#[test]
fn the_line_names_only_pools_that_exist() {
    let count = |used, places| Some(Count { used, places });
    let [points, textures] = Pool::ALL;
    assert_eq!(render([(points, (None, 0)), (textures, (None, 0))]), None);
    assert_eq!(
        render([(points, (count(812, 1_500), 1_020)), (textures, (count(22_844, 40_000), 28_100))]).unwrap(),
        "the game's fixed pools: vehicle spawn points 812 of 1500 (most 1020), streamed textures in use 22844 of 40000 (most 28100)"
    );
    assert_eq!(
        render([(points, (None, 0)), (textures, (count(1, 40_000), 1))]).unwrap(),
        "the game's fixed pools: streamed textures in use 1 of 40000 (most 1)"
    );
}

#[test]
fn the_stub_calls_the_stop_with_its_pool() {
    let stub = install::full_stub(Pool::LoadedTextures, 0x1122_3344_5566_7788);
    assert_eq!(&stub[..7], &[0xB9, 1, 0, 0, 0, 0x48, 0xB8]);
    assert_eq!(&stub[7..15], &0x1122_3344_5566_7788u64.to_le_bytes());
    assert_eq!(&stub[15..], &[0xFF, 0xD0]);
}
