//! The rows and their refusals, which events end the title, and the two hooks
//! over functions of ours.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

use enginehook_seam::sitetable::{Field, ImageIdentity, SiteTable};

use super::install::{Form, decode, install_table, ordered};
use super::{EVENT, EXIT_GAME, NAME_AT, SHOW, confirmed, menu_event, row_shown, tell};

const ROWS: &str = include_str!("../../sites/exit-game.toml");

/// The hash the title gives a name.
fn hash(name: &str) -> u32 {
    let mut h = 0u32;
    for byte in name.to_ascii_lowercase().bytes() {
        h = h.wrapping_add(u32::from(byte));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

#[test]
fn the_event_is_the_hash_of_its_name() {
    assert_eq!(hash("EXIT_GAME"), EXIT_GAME);
}

#[test]
fn the_rows_decode_event_first_and_other_rows_are_refused() {
    let table = SiteTable::parse(ROWS).expect("the rows parse");
    assert!(table.verify_sites().is_empty());
    let rows: Vec<_> = table.sites.iter().map(|site| decode(site).unwrap()).collect();
    let order = ordered(&rows).unwrap().map(|row| row.form);
    assert_eq!(order, [Form::Event, Form::Shown { target: 0x23a_d380 }]);
    // The row alone, the event alone, one of them twice.
    for wrong in [&rows[..1], &rows[1..], &[rows[0], rows[0]], &[]] {
        assert_eq!(ordered(wrong).unwrap_err().to_string(), "exit-game-site-row");
    }
    for (site, field) in [(0, "form"), (0, "target_rva"), (1, "form")] {
        let mut changed = table.clone();
        changed.sites[site].fields.remove(field);
        assert_eq!(decode(&changed.sites[site]).unwrap_err().to_string(), "exit-game-site-row", "{field}");
    }
    let mut changed = table.clone();
    changed.sites[1].bytes[0] ^= 1;
    assert_eq!(decode(&changed.sites[1]).unwrap_err().to_string(), "exit-game-site-row");
}

#[test]
fn another_image_and_other_bytes_are_refused_by_name() {
    let table = SiteTable::parse(ROWS).unwrap();
    let other = ImageIdentity { size: table.image.size.map(|size| size + 1), ..table.image.clone() };
    assert_eq!(install_table(&table, 0, &other).unwrap_err().to_string(), "exit-game-image-mismatch");
    // An image of zeros where the rows are: nothing is written.
    let mut near = table.clone();
    let image = vec![0u8; 64];
    for (site, rva) in near.sites.iter_mut().zip([0u64, 16]) {
        site.rva = Some(rva);
    }
    // The call's stated target follows its place.
    let target = 5 + i64::from(i32::from_le_bytes(near.sites[0].bytes[1..5].try_into().unwrap()));
    near.sites[0].fields.insert("target_rva".into(), Field::Int(target));
    let refused = install_table(&near, image.as_ptr() as usize, &near.image).unwrap_err();
    assert_eq!(refused.to_string(), "exit-game-site-bytes");
    assert!(image.iter().all(|byte| *byte == 0));
}

#[test]
fn only_the_yes_of_our_row_ends_the_title() {
    assert!(confirmed(EXIT_GAME, true));
    assert!(!confirmed(EXIT_GAME, false), "another mode's own row");
    assert!(!confirmed(hash("PAUSE_MENU"), true));
}

#[test]
fn the_hooks_show_the_row_and_take_one_event() {
    static SHOWN: AtomicUsize = AtomicUsize::new(0);
    static PASSED: AtomicU32 = AtomicU32::new(0);
    static ENDED: AtomicU32 = AtomicU32::new(0);
    extern "system" fn show(menu: usize, shown: u8) -> usize {
        SHOWN.store(menu + usize::from(shown), Relaxed);
        7
    }
    extern "system" fn event(state: usize) -> usize {
        // SAFETY: the test's own state.
        PASSED.store(unsafe { ((state + NAME_AT) as *const u32).read_unaligned() }, Relaxed);
        1
    }
    SHOW.store(show as *const () as usize, Relaxed);
    EVENT.store(event as *const () as usize, Relaxed);
    assert!(tell(|| {
        ENDED.fetch_add(1, Relaxed);
    }));
    let state = |name: u32| {
        let mut state = [0u32; 12];
        state[NAME_AT / 4] = name;
        state
    };
    let (exit, other) = (state(EXIT_GAME), state(9));
    let at = |state: &[u32; 12]| state.as_ptr() as usize;

    // Story: the title hides the row.
    assert_eq!(row_shown(0x10, 0), 7);
    assert_eq!(SHOWN.load(Relaxed), 0x11);
    assert_eq!(menu_event(at(&other)), 1);
    assert_eq!((PASSED.load(Relaxed), ENDED.load(Relaxed)), (9, 0));
    assert_eq!(menu_event(at(&exit)), 0);
    assert_eq!((PASSED.load(Relaxed), ENDED.load(Relaxed)), (9, 1), "ended here, not passed on");

    // Another mode: the title's own row, the title's own event.
    assert_eq!(row_shown(0x20, 1), 7);
    assert_eq!(SHOWN.load(Relaxed), 0x21);
    assert_eq!(menu_event(at(&exit)), 1);
    assert_eq!((PASSED.load(Relaxed), ENDED.load(Relaxed)), (EXIT_GAME, 1));
}
