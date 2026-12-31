//! What a raise reads when its slot holds a part of it, on real shapes (pure).

use super::*;
use crate::dstorage::texture_store::units::{SubmitAt, UnitId, coarsest_mip, spans, unit_id};
use crate::dstorage::textures::stream::tests::{BC1_1024, BC7_TALL, CUBE_BC7_128, XG_ARRAY, build, cube_record};
use crate::dstorage::textures::stream::{StreamPlan, StreamRead, StreamTexture, plan, texture};

/// Where the chain starts in its archive.
const CHAIN: u64 = 0x12_3000;

fn shapes() -> Vec<(LayoutRecord, StreamTexture)> {
    let of = |(a1, a2)| {
        let record = LayoutRecord::from_bytes(&build(a1, a2));
        let shape = texture(&record).unwrap();
        (record, shape)
    };
    [BC1_1024, BC7_TALL, XG_ARRAY].map(of).into()
}

fn read(record: &LayoutRecord, shape: &StreamTexture, tag: u32, state: u32) -> StreamRead {
    match plan(record, shape, tag, state).unwrap() {
        StreamPlan::Read { read, .. } => read,
        StreamPlan::Clamp { .. } => panic!("a raise reads"),
    }
}

/// The units `part` of the engine's read `asked`, each with its place in the file.
fn units(record: &LayoutRecord, shape: &StreamTexture, asked: StreamRead, part: StreamRead) -> Vec<UnitId> {
    let at = |stream: u32| CHAIN + (u64::from(record.start[stream as usize]) * u64::from(record.planes) << 12);
    let submits: Vec<SubmitAt> =
        asked.submits(record).map(|s| SubmitAt { logical: at(s.stream) + s.file_extra, dest: s.dest, size: s.size }).collect();
    let spans = spans(shape, part.top, part.first_mip, part.last_mip, coarsest_mip(record).unwrap()).unwrap();
    spans.iter().map(|span| unit_id(span, part.top, 1, &submits, &[]).expect("one place in the file")).collect()
}

fn sorted(mut units: Vec<UnitId>) -> Vec<UnitId> {
    units.sort_by_key(|u| u.first);
    units
}

/// What is read and what the lower state had read are the units of a first
/// residency at the new state: the same bytes of the file, none missing, none twice.
#[test]
fn a_raise_reads_what_the_lower_state_did_not() {
    let mut shorter = 0;
    for (record, shape) in shapes() {
        let n = record.streams();
        for tag in 1..n {
            for state in tag + 1..=n {
                let (asked, lower, whole) = (read(&record, &shape, tag, state), read(&record, &shape, 0, tag), read(&record, &shape, 0, state));
                let part = read_until(&record, &shape, asked, n - tag);
                assert_eq!((part.first_mip, part.last_mip), (n - state, n - tag - 1), "{tag} -> {state}");
                shorter += u32::from(part != asked);
                let mut both = units(&record, &shape, asked, part);
                both.extend(units(&record, &shape, lower, lower));
                assert_eq!(sorted(both), sorted(units(&record, &shape, whole, whole)), "{tag} -> {state}");
            }
        }
    }
    assert!(shorter > 0, "a small state's read is the whole prefix");
}

/// A lowered texture still holds levels its state does not name.
#[test]
fn a_raise_does_not_read_the_levels_a_lowering_left() {
    for (record, shape) in shapes() {
        let n = record.streams();
        let asked = read(&record, &shape, 1, n);
        for from in 1..n {
            let part = read_until(&record, &shape, asked, from);
            assert_eq!((part.first_mip, part.last_mip), (0, from - 1));
            let all = units(&record, &shape, asked, asked);
            assert!(units(&record, &shape, asked, part).iter().all(|unit| all.contains(unit)));
        }
    }
}

#[test]
fn what_cannot_be_split_is_read_whole() {
    let record = cube_record(CUBE_BC7_128);
    let shape = texture(&record).unwrap();
    let asked = read(&record, &shape, 0, record.streams());
    for from in 0..=shape.desc.mips {
        assert_eq!(read_until(&record, &shape, asked, from), asked, "each state of a cube is an image of its own");
    }
    for (record, shape) in shapes() {
        let asked = read(&record, &shape, 0, record.streams());
        for from in [0, shape.desc.mips - 1, shape.desc.mips] {
            assert_eq!(read_until(&record, &shape, asked, from), asked, "nothing held, or a part of the smallest unit");
        }
    }
}
