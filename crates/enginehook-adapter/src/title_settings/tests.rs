//! The rows, the plan and the request copy.

use enginehook_seam::sitetable::{SiteEntry, SiteTable};
use enginehook_settings::knobs::{self, KNOB_COUNT, KNOBS, Store};

use super::decode::{
    Held, UPDATE_ENTRY, apply_store_target, chosen_scale, clear_target, gate, plan, request_copy, start_store_target,
};
use super::{BAD_ROW, SEAM};

const ROWS: &str = include_str!("../../sites/title-settings.toml");

fn table() -> SiteTable {
    SiteTable::parse(ROWS).expect("the rows parse")
}

#[test]
fn the_rows_decode_into_the_plan() {
    let table = table();
    assert!(table.verify_sites().is_empty());
    assert!(table.image.is_known());
    let rows: Vec<&SiteEntry> = table.by_seam(SEAM).collect();
    assert_eq!(rows.len(), 12);
    let plan = plan(&rows).expect("the plan");
    assert_eq!(plan.update_rva, 0xcab420);
    assert_eq!(plan.update_bytes, UPDATE_ENTRY);
    assert_eq!(plan.request_rva, 0x2244bf0);
    assert_eq!(plan.diff_rva, 0x22448c0);
    assert_eq!(plan.graph_end_rva, 0x21b8c80);
    assert_eq!(plan.graph_end_bytes, UPDATE_ENTRY);
    // The encoded displacement is the runtime global +0x9844898.
    assert_eq!(plan.boot_graph_rva, 0x9844898);
    assert_eq!((plan.play.call_rva, plan.play.meeting_rva), (0x8126a2, 0x23cf6a0));
    assert_eq!((plan.play.apply_call.0, plan.play.apply_rva), (0xcab468, 0x2246720));
    assert_eq!(plan.world.call_rva, 0x5bfd96a);
    assert_eq!(plan.world.start_rva, 0x1df5040);
    assert_eq!(plan.world.scale_rva, 0xa15e200);
    assert_eq!(plan.loading.words_rva, [0xa21_0d70, 0xa21_0d60]);
    assert_eq!(plan.loading.unwaited_rva, 0xa21_0d85);
    assert_eq!(plan.layout.current, 0x848);
    assert_eq!(plan.layout.collection, 0x450);
    assert_eq!(plan.layout.wrapper_len, 0x6f8);
    // The two waiting copies follow the current wrapper back to back.
    assert_eq!(plan.layout.current + plan.layout.wrapper_len, 0xf40);
    assert_eq!(plan.layout.apply_flag, 0x2488);
    assert_eq!(plan.layout.deferred_flag, 0x248b);
}

#[test]
fn a_missing_or_doubled_row_is_refused() {
    let table = table();
    let rows: Vec<&SiteEntry> = table.by_seam(SEAM).collect();
    assert_eq!(plan(&rows[..2]), Err(BAD_ROW));
    assert_eq!(plan(&rows[..3]), Err(BAD_ROW), "no reset diff row");
    assert_eq!(plan(&rows[..4]), Err(BAD_ROW), "no boot-graph end row");
    assert_eq!(plan(&rows[..7]), Err(BAD_ROW), "no apply store row");
    assert_eq!(plan(&rows[..8]), Err(BAD_ROW), "no loading words row");
    assert_eq!(plan(&rows[..9]), Err(BAD_ROW), "no unwaited store row");
    assert_eq!(plan(&rows[..10]), Err(BAD_ROW), "no play frame row");
    assert_eq!(plan(&rows[..11]), Err(BAD_ROW), "no apply call row");
    let mut doubled = rows.clone();
    doubled.push(rows[0]);
    assert_eq!(plan(&doubled), Err(BAD_ROW));
}

#[test]
fn the_start_and_the_apply_must_write_one_global() {
    let table = table();
    let bytes = |name: &str| table.entry(name).expect("the row").bytes.clone();
    let (start, apply) = (bytes("world_start_store"), bytes("apply_store"));
    assert_eq!(start_store_target(0x1df5044, &start), Some(0xa15e200));
    assert_eq!(apply_store_target(0x224360a, &apply), Some((0xd4, 0xa15e200)));
    assert_eq!(start_store_target(0x1df5044, &start[..16]), None, "cut short");
    assert_eq!(apply_store_target(0x224360a, &start), None, "another shape");
    // The apply's store moved by four bytes: another global, or another member.
    for at in [4, 12] {
        let mut entry = table.entry("apply_store").expect("the row").clone();
        entry.bytes[at] = entry.bytes[at].wrapping_add(4);
        entry.blake3 = enginehook_seam::sitetable::blake3_hex(&entry.bytes);
        let rows: Vec<&SiteEntry> =
            table.sites.iter().map(|row| if row.name == entry.name { &entry } else { row }).collect();
        assert_eq!(plan(&rows), Err(BAD_ROW), "byte {at}");
    }
}

#[test]
fn another_read_of_the_loading_words_is_refused() {
    let table = table();
    // Another register, a misaligned word, a store of 0.
    for (name, at, byte) in [("loading_words", 2, 0x0D), ("loading_words", 10, 0x4D), ("unwaited_store", 1, 0)] {
        let mut entry = table.entry(name).expect("the row").clone();
        entry.bytes[at] = byte;
        entry.blake3 = enginehook_seam::sitetable::blake3_hex(&entry.bytes);
        let rows: Vec<&SiteEntry> =
            table.sites.iter().map(|row| if row.name == entry.name { &entry } else { row }).collect();
        assert_eq!(plan(&rows), Err(BAD_ROW), "{name} byte {at}");
    }
}

/// The apply a played frame calls is the one the title's update calls.
#[test]
fn an_apply_call_outside_the_update_is_refused() {
    let table = table();
    for rva in [0xcab41f, 0xcab420 + 103] {
        let mut entry = table.entry("update_apply_call").expect("the row").clone();
        entry.rva = Some(rva);
        let rows: Vec<&SiteEntry> =
            table.sites.iter().map(|row| if row.name == entry.name { &entry } else { row }).collect();
        assert_eq!(plan(&rows), Err(BAD_ROW), "{rva:#x}");
    }
}

/// What the first apply holds already, a later request asks again without a
/// change: the title compares the two wrappers and does nothing.
#[test]
fn a_request_for_what_the_title_started_with_changes_nothing() {
    use crate::profile_override::decode::{in_wrapper, write_start};
    let mut choices = [None; KNOB_COUNT];
    for key in ["local_light_maps", "planar_reflections", "texture_streaming"] {
        choices[knobs::by_key(key).expect("the row")] = Some(0);
    }
    let stores = knobs::TitleRequest::with_restore(&choices, &[None; KNOB_COUNT]).stores;
    assert_eq!(stores.len(), 3);
    let mut wrapper = vec![0xAAu8; 0x6f8];
    assert!(write_start(&mut wrapper, &in_wrapper(stores.clone(), 0x450, 0x6f8).expect("inside")));
    assert_eq!((&wrapper[0x4b8..0x4bc], &wrapper[0x4bc..0x4c0]), (&[0; 4][..], &[0; 4][..]), "+0x450 +0x68 and +0x6C");
    assert_eq!(wrapper.iter().filter(|byte| **byte != 0xAA).count(), 12);
    let copy = request_copy(&wrapper, 0x450, &stores).expect("inside");
    // SAFETY: the words hold the copy's bytes.
    let bytes = unsafe { std::slice::from_raw_parts(copy.as_ptr().cast::<u8>(), wrapper.len()) };
    assert_eq!(bytes, wrapper);
}

#[test]
fn only_a_chosen_draw_distance_is_put_back() {
    let index = knobs::by_key(knobs::DRAW_DISTANCE).expect("the row");
    let mut choices = [None; KNOB_COUNT];
    assert_eq!(chosen_scale(&choices), None, "left to the title: nothing is written");
    let half = KNOBS[index].kind.choice_of_bits(0.5f32.to_bits()).expect("offered");
    choices[index] = Some(half);
    assert_eq!(chosen_scale(&choices), Some(0.5f32.to_bits()));
}

#[test]
fn the_clear_target_is_rip_relative() {
    assert_eq!(clear_target(0x100, &[0x48, 0xC7, 0x05, 0x10, 0, 0, 0, 0, 0, 0, 0]), Some(0x100 + 11 + 0x10));
    assert_eq!(clear_target(0x100, &[0x48, 0xC7, 0x05, 0x10, 0, 0, 0, 1, 0, 0, 0]), None, "not a clear");
    assert_eq!(clear_target(0x100, &[0x48, 0xC7, 0x05]), None);
}

#[test]
fn a_request_waits_for_the_boot_and_the_titles_own_requests() {
    assert_eq!(gate(0, 0, true, 0, false), Ok(()));
    assert_eq!(gate(1, 0, true, 0, false), Err(Held::Queued), "the title's request waits");
    assert_eq!(gate(0, 1, true, 0, false), Err(Held::FrameReset), "a request parked for the frame reset");
    assert_eq!(gate(1, 1, true, 0, false), Err(Held::FrameReset), "the reset is named first");
    assert_eq!(gate(0, 0, false, 0, false), Err(Held::Booting), "the boot graph's end has not returned");
    assert_eq!(gate(0, 1, true, 0x1000, false), Err(Held::Booting), "the boot graph still runs");
    assert_eq!(gate(0, 0, true, 0, true), Err(Held::Booting), "a loading picture that waits for nobody");
    for held in [Held::Booting, Held::Queued, Held::FrameReset] {
        assert!(held.text().starts_with("Waiting for the game"), "{held:?}");
    }
}

#[test]
fn the_copy_changes_only_the_asked_levels() {
    let current: Vec<u8> = (0..0x6f8u32).map(|i| i as u8).collect();
    let store = |offset, value, width| Store { offset, value, width, deferred: false };
    let copy = request_copy(&current, 0x450, &[store(0x50, 3, 4), store(0x7c, 0, 4), store(0x159, 1, 1)])
        .expect("inside");
    // SAFETY: the words hold the copy's bytes.
    let bytes = unsafe { std::slice::from_raw_parts(copy.as_ptr().cast::<u8>(), current.len()) };
    for (i, (&a, &b)) in current.iter().zip(bytes).enumerate() {
        if (0x4a0..0x4a4).contains(&i) || (0x4cc..0x4d0).contains(&i) || i == 0x5a9 {
            continue;
        }
        assert_eq!(a, b, "byte {i:#x}");
    }
    assert_eq!(&bytes[0x4a0..0x4a4], &3u32.to_le_bytes());
    assert_eq!(&bytes[0x4cc..0x4d0], &0u32.to_le_bytes());
    assert_eq!(bytes[0x5a9], 1, "a bool member is one byte");
    assert!(request_copy(&current, 0x450, &[store(0x2a8, 1, 4)]).is_none(), "outside the wrapper");
    assert!(request_copy(&current, 0x450, &[store(0x2a7, 1, 1)]).is_some(), "the last byte");
    assert!(request_copy(&current, 0x450, &[store(0x50, 1, 2)]).is_none(), "no such width");
}

#[cfg(windows)]
#[test]
fn the_audit_refuses_what_the_install_plan_refuses() {
    use enginehook_seam::sitetable::ImageIdentity;
    let identity = |t: &SiteTable| ImageIdentity {
        blake3: t.image.blake3.clone(),
        sha256: t.image.sha256.clone(),
        size: t.image.size,
    };
    let table = table();
    let end = |e: &SiteEntry| e.rva.expect("rva") as usize + e.bytes.len();
    let mut image = vec![0u8; table.sites.iter().map(end).max().expect("rows")];
    for entry in &table.sites {
        image[end(entry) - entry.bytes.len()..end(entry)].copy_from_slice(&entry.bytes);
    }
    let report = super::install::audit_table(&table, &image, &identity(&table));
    assert!(report.accepted(), "{:?}", report.whole);
    assert_eq!(report.rows.iter().filter(|row| row.patches).count(), 4, "the update, the boot-graph end, the calls of the world start and of the played frame");
    // A request flag inside the current wrapper: the rows verify, the plan
    // does not.
    let wrong = SiteTable::parse(&ROWS.replace("apply_flag = 0x2488", "apply_flag = 0x900")).expect("parses");
    let report = super::install::audit_table(&wrong, &image, &identity(&wrong));
    assert!(report.rows.iter().all(|row| row.verdict.is_ok()));
    assert_eq!(report.whole, Err(BAD_ROW));
}
