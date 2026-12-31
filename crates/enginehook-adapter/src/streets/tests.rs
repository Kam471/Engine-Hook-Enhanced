use std::sync::atomic::Ordering::Release;

use enginehook_seam::sitetable::SiteTable;

use super::install::{decode, shape};
use super::*;

const ROWS: &str = include_str!("../../sites/streets.toml");

#[test]
fn the_places_are_whole() {
    let table = SiteTable::parse(ROWS).expect("the rows parse");
    assert!(table.verify_sites().is_empty());
    let rows: Vec<_> = table.sites.iter().map(|row| decode(row).expect("a row")).collect();
    assert!(shape(&rows).is_ok() && shape(&rows[1..]).is_err());
    let row = |name| rows.iter().find(|row| row.name == name).map(|row| (row.rva, row.relative));
    assert_eq!((row("people"), row("car_detail")), (Some((0x4ed_4f00, Some(4))), Some((0x4e6_fb30, None))));
    assert_eq!(rows.iter().find_map(|row| row.to), Some(0x162_ddb0));
    let mut other = table.image.clone();
    other.blake3 = "0".repeat(64);
    assert_eq!(install_table(&table, 0, &other).unwrap_err().name(), "streets-image-mismatch");
}

/// The one test of the shared numbers.
#[test]
fn the_titles_numbers_are_multiplied() {
    extern "system" fn titles(a: f32, b: u32) -> f32 {
        a * b as f32
    }
    for slot in [&PEOPLE_AT_ONCE, &PEOPLE_THERE, &PEOPLE_BUSY, &CARS_THERE, &CARS_PARKED, &CAR_DETAIL] {
        slot.store(titles as *const () as usize, Release);
    }
    let all = || {
        [people_at_once, people, people_busy, cars, cars_parked, car_detail].map(|f: extern "system" fn()| {
            // SAFETY: each passes everything on to the function above.
            unsafe { std::mem::transmute::<extern "system" fn(), extern "system" fn(f32, u32) -> f32>(f)(0.5, 4) }
        })
    };
    set(1.0, 1.0, 1.0);
    assert_eq!(all(), [2.0; 6]);
    set(1.5, 0.5, 0.25);
    assert_eq!(all(), [2.0, 3.0, 3.0, 1.0, 1.0, 0.5]);
    set(1.0, 1.0, 1.0);
}
