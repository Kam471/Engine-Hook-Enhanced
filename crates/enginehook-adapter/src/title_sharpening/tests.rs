//! The rows, the global they agree on, the refusals and what is stored.

use enginehook_seam::sitetable::SiteTable;

use super::install::{Plan, Row, What, decode, plan};
use super::*;

const ROWS: &str = include_str!("../../sites/title-sharpening.toml");

fn table() -> SiteTable {
    SiteTable::parse(ROWS).expect("the rows parse")
}

#[test]
fn the_rows_agree_on_one_global_and_the_settings_member() {
    let table = table();
    assert!(table.verify_sites().is_empty());
    let rows: Vec<Row<'_>> = table.sites.iter().map(|s| decode(s).unwrap()).collect();
    assert_eq!(rows.len(), 4);
    assert_eq!(plan(&rows), Ok(Plan { global_rva: 0xAB4_6804, member: 0x848 + 0x2C8 }));
}

#[test]
fn a_missing_doubled_or_changed_row_is_refused() {
    let table = table();
    let all: Vec<Row<'_>> = table.sites.iter().map(|s| decode(s).unwrap()).collect();
    for skip in 0..all.len() {
        let mut rest = all.clone();
        let row = rest.remove(skip);
        assert!(plan(&rest).is_err(), "row {skip} missing");
        rest.extend([row, row]);
        assert!(plan(&rest).is_err(), "row {skip} twice");
        let mut other = all.clone();
        other[skip].what = match row.what {
            What::Take { member, global } => What::Take { member, global: global + 4 },
            What::Current(at) => What::Current(at + 1),
            What::Read(global) => What::Read(global + 4),
        };
        assert!(plan(&other).is_err(), "row {skip} names something else");
        let mut changed = table.clone();
        changed.sites[skip].bytes[1] ^= 1;
        assert!(decode(&changed.sites[skip]).is_err(), "row {skip} changed");
    }
}

#[test]
fn the_choice_stands_and_the_titles_own_comes_back() {
    let (global, held) = (AtomicU32::new(1.0f32.to_bits()), AtomicBool::new(false));
    let now = || f32::from_bits(global.load(Ordering::Relaxed));
    let put = |choice, own: f32| follow(&global, &held, choice, || own.to_bits());
    assert!(!follow(&global, &held, None, || unreachable!("left to the title, nothing is asked")));
    assert!(put(Some(0.25), 1.0) && now() == 0.25);
    assert!(!put(Some(0.25), 1.0), "already there");
    // The title's settings changed: it stored its own again.
    global.store(0.5f32.to_bits(), Ordering::Relaxed);
    assert!(put(Some(0.25), 0.5) && now() == 0.25);
    assert!(put(None, 0.5) && now() == 0.5, "what its settings hold now");
    global.store(0.75f32.to_bits(), Ordering::Relaxed);
    assert!(!put(None, 0.75) && now() == 0.75, "and from then on it is the title's");
}
