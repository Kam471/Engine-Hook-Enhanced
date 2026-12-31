use super::*;

/// The names are in the players' stores.
#[test]
fn the_columns_keep_their_names_and_makers() {
    let of = |card: &Card| (card.name, card.vendor, card.ags);
    assert_eq!(of(&AMD_AGS), ("amd-ags", 0x1002, true));
    assert_eq!(of(&AMD_PLAIN), ("standard", 0x1002, false));
    assert_eq!(of(&NVIDIA), ("nvidia (experimental, not tested)", 0x10de, false));
    assert_eq!(of(&INTEL), ("intel (experimental, not tested)", 0x8086, false));
    with_each_card(|card| assert!(named(card.name).is_some_and(|found| std::ptr::eq(found, card))));
    assert!(named("another").is_none());
}

#[test]
fn only_an_nvidia_update_goes_without_the_compaction_flag() {
    with_each_card(|card| {
        // ALLOW_UPDATE | ALLOW_COMPACTION, then with PERFORM_UPDATE.
        assert_eq!(card.build_flags(0x3), 0x3);
        assert_eq!(card.build_flags(0x23), if card.name == NVIDIA.name { 0x21 } else { 0x23 });
    });
}

#[test]
fn only_a_column_with_a_lane_count_checks_it() {
    // One size; a driver that chooses; an Arc A's answer and an Arc B's; two
    // that are no card of the title.
    let asked = [(32, 32), (32, 64), (8, 32), (16, 32), (4, 32), (8, 16)];
    let of = |card: &Card| asked.map(|(least, most)| card.lane_refusal(least, most));
    assert_eq!(of(&AMD_AGS), [None; 6]);
    assert_eq!(of(&AMD_PLAIN), [None; 6]);
    let no = Some("nvidia-lane-count");
    assert_eq!(of(&NVIDIA), [None, no, no, no, no, no]);
    let no = Some("intel-lane-count");
    assert_eq!(of(&INTEL), [None, no, None, None, no, no]);
}

#[test]
fn a_card_before_the_arc_b_series_is_named_by_what_it_lacks() {
    with_each_card(|card| {
        assert_eq!(card.atomics_refusal(true), None);
        let name = "intel-card-without-64-bit-atomics-on-typed-views";
        assert_eq!(card.atomics_refusal(false), (card.vendor == INTEL.vendor).then_some(name));
    });
}

#[test]
fn a_test_leaves_the_threads_column_as_it_was() {
    let before = card().name;
    with_card(&NVIDIA, || {
        with_card(&INTEL, || assert_eq!(card().name, INTEL.name));
        assert_eq!(card().name, NVIDIA.name);
    });
    assert_eq!(card().name, before);
}
