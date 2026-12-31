//! The rows, the table they agree on, the refusals and the numbers chosen.

use enginehook_seam::sitetable::SiteTable;

use super::install::{GRASS, Row, What, decode, plan};
use super::*;

const ROWS: &str = include_str!("../../sites/title-distances.toml");

/// What the title's own function writes for the normal and the small console,
/// where the two differ (the function run alone on the image's bytes).
const TITLE: [(usize, f32, f32); LEVELS] = [
    (0x10, 0.8, 0.5),
    (0x48, 0.5, 0.3),
    (0x4C, 0.8, 0.6),
    (0x50, 0.8, 0.4),
    (0x54, 0.8, 0.4),
    (0x58, 0.8, 0.4),
    (0x5C, 0.9, 0.8),
    (0x64, 0.8, 0.7),
    (0x68, 0.6, 0.5),
    (0x70, 0.5, 0.4),
    (0x74, 0.85, 0.4),
    (0x78, 0.8, 0.7),
];

fn table() -> SiteTable {
    SiteTable::parse(ROWS).expect("the rows parse")
}

fn levels() -> [Level; LEVELS] {
    let table = table();
    let rows: Vec<Row<'_>> = table.sites.iter().map(|s| decode(s).unwrap()).collect();
    plan(&rows).unwrap().levels
}

#[test]
fn the_rows_agree_on_one_table_and_the_titles_small_numbers() {
    let table = table();
    assert!(table.verify_sites().is_empty());
    let all: Vec<Row<'_>> = table.sites.iter().map(|s| decode(s).unwrap()).collect();
    assert_eq!(all.len(), 23);
    let found = plan(&all).unwrap();
    assert_eq!(found.table_rva, 0xA15_E080);
    assert_eq!(found.levels.map(|level| (level.entry, level.small)), TITLE.map(|(entry, _, small)| (entry, small)));
}

#[test]
fn a_missing_doubled_or_changed_row_is_refused() {
    let table = table();
    let all: Vec<Row<'_>> = table.sites.iter().map(|s| decode(s).unwrap()).collect();
    for skip in 0..all.len() {
        // One read less still proves the table; a read is refused when it
        // names another place.
        let is_read = matches!(all[skip].what, What::Read(..));
        let mut rest = all.clone();
        let row = rest.remove(skip);
        assert_eq!(plan(&rest).is_err(), !is_read, "row {skip} missing");
        rest.extend([row, row]);
        assert_eq!(plan(&rest).is_err(), !is_read, "row {skip} twice");
        let mut other = all.clone();
        other[skip].what = match row.what {
            What::Call(at) => What::Call(at + 1),
            What::Fill { last } => What::Fill { last: !last },
            What::Table(at) => What::Table(at + 4),
            What::Read(entry, at) => What::Read(entry + 4, at),
            What::Level(level) => What::Level(Level { entry: if level.entry == GRASS { 0x48 } else { GRASS }, ..level }),
        };
        assert!(plan(&other).is_err(), "row {skip} names something else");
        let mut changed = table.clone();
        changed.sites[skip].bytes[3] ^= 1;
        assert!(decode(&changed.sites[skip]).is_err(), "row {skip} changed");
    }
}

#[test]
fn only_the_chosen_entries_go_down_and_the_titles_own_come_back() {
    let levels = levels();
    let own = TITLE.map(|(_, own, _)| own);
    let mut table = [1.0f32; 32];
    for (entry, own, _) in TITLE {
        table[entry / 4] = own;
    }
    let shipped = table;
    let at = table.as_mut_ptr() as usize;
    // SAFETY: 32 aligned floats of this test, read and written through `at`.
    let put = |choice| unsafe { store(at, &levels, &own, choice) };
    let now = || unsafe { (at as *const [f32; 32]).read_volatile() };
    assert_eq!(put(Distances::default()), 0, "the title's own: nothing is written");
    assert_eq!(now(), shipped);

    let grass = |grass| Distances { grass, ..Distances::default() };
    assert_eq!(put(grass(GrassDistance::SeriesS)), 1);
    assert_eq!(now()[4], 0.5);
    assert_eq!(put(grass(GrassDistance::Between)), 1);
    assert!((now()[4] - 0.65).abs() < 1e-6);

    let world = Distances { world: WorldDistances::SeriesS, ..Distances::default() };
    assert_eq!(put(world), LEVELS, "the grass goes back, the others go down");
    for (entry, own, small) in TITLE {
        assert_eq!(now()[entry / 4], if entry == GRASS { own } else { small });
    }
    assert_eq!(put(world), 0, "already there");
    assert_eq!(put(Distances::default()), LEVELS - 1);
    assert_eq!(now(), shipped, "no other entry was touched");
}

#[test]
fn a_title_that_already_has_the_small_numbers_is_never_raised() {
    let every = [GrassDistance::Title, GrassDistance::Between, GrassDistance::SeriesS]
        .into_iter()
        .flat_map(|grass| WorldDistances::ALL.map(|world| Distances { grass, world }));
    for choice in every {
        assert_eq!(Distances::of_code(choice.code()), choice);
        for level in levels() {
            assert_eq!(asked(&level, level.small, choice), level.small);
            assert_eq!(asked(&level, level.small / 2.0, choice), level.small / 2.0);
        }
    }
}
