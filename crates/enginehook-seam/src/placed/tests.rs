use super::*;
use crate::patch::{patch, replace};
use crate::test_support::Page;

fn noted() -> usize {
    PLACES.lock().unwrap_or_else(|e| e.into_inner()).len()
}

/// The places of `page` after the first `before`: the list is the process's,
/// and a page that another test gave back may have lain here.
fn places_of(page: &Page, before: usize) -> Vec<(usize, usize)> {
    let all = PLACES.lock().unwrap_or_else(|e| e.into_inner());
    all[before..].iter().copied().filter(|(at, _)| (page.at(0)..page.at(0) + 0x1000).contains(at)).collect()
}

extern "C" fn seven() -> i32 {
    7
}

#[test]
fn a_change_over_a_place_of_ours_is_found_and_one_beside_it_is_not() {
    let page = Page::new().expect("a code page");
    let before = noted();
    let old = [0x55u8, 0x48, 0x89, 0xe5, 0xc3];
    page.write(0x100, &old);
    page.write(0x200, &old);
    // SAFETY: synthetic code that nothing runs.
    unsafe { patch(page.at(0x100), &old, &[0x90; 5]) }.expect("a patch");
    // SAFETY: as above.
    unsafe { replace(page.at(0x200), &old, seven as *const () as usize) }.expect("a replacement");
    let ours = Placed::of(&places_of(&page, before));
    assert_eq!((ours.count(), ours.changed()), (2, None));
    page.write(0x105, &[1]);
    page.write(0xff, &[1]);
    assert_eq!(ours.changed(), None, "not ours");
    page.write(0x204, &[0x77]);
    assert_eq!(ours.changed(), Some(page.at(0x204)));
}

#[test]
fn a_changed_place_can_be_released_and_the_others_stay_guarded() {
    let page = Page::new().expect("a code page");
    let before = noted();
    let old = [0x55u8, 0x48, 0x89, 0xe5, 0xc3];
    page.write(0x100, &old);
    page.write(0x200, &old);
    // SAFETY: synthetic code that nothing runs.
    unsafe { patch(page.at(0x100), &old, &[0x90; 5]) }.expect("a patch");
    // SAFETY: as above.
    unsafe { replace(page.at(0x200), &old, seven as *const () as usize) }.expect("a replacement");
    let mut ours = Placed::of(&places_of(&page, before));
    assert!(ours.changed_places().is_empty());
    page.write(0x102, &[0x77]);
    page.write(0x203, &[0x77]);
    assert_eq!(
        ours.changed_places(),
        [
            Changed { place: page.at(0x100), at: page.at(0x102) },
            Changed { place: page.at(0x200), at: page.at(0x203) },
        ]
    );
    ours.release(page.at(0x100));
    assert_eq!(ours.count(), 1);
    assert_eq!(
        ours.changed_places(),
        [Changed { place: page.at(0x200), at: page.at(0x203) }]
    );
    page.write(0x102, &[0x78]);
    assert_eq!(ours.changed(), Some(page.at(0x203)), "the released place is no longer looked at");
}

#[test]
fn a_write_that_was_refused_is_no_place_of_ours() {
    let page = Page::new().expect("a code page");
    let before = noted();
    page.write(0x100, &[0xc3; 5]);
    // SAFETY: as above.
    unsafe { patch(page.at(0x100), &[0x90; 5], &[0x55; 5]) }.expect_err("other code");
    assert!(places_of(&page, before).is_empty());
}
