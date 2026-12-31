use enginehook_contract::accel::{AccelDecode, AccelGeometryFlags, AccelIndex, AccelPacked, AccelQuantized, AccelTriangles};

use super::*;

fn triangles(index_format: u32) -> AccelTriangles {
    AccelTriangles {
        vertex_buffer: 0x10_0000,
        vertex_stride: 12,
        vertex_count: 1000,
        vertex_format: 6,
        index: Some(AccelIndex { buffer: 0x80_0000, format: index_format, count: 300 }),
        transform: None,
        flags: AccelGeometryFlags::default(),
        decode: AccelDecode::default(),
    }
}

#[test]
fn a_plain_geometry_reads_its_vertices_and_its_indices() {
    let ranges = geometry_ranges(&[AccelGeometry::Triangles(triangles(R16_UINT))]);
    assert_eq!(
        ranges,
        [
            Range { role: Role::Vertices, geometry: 0, start: 0x10_0000, asked: 12_000, reach: 65_536 * 12 },
            Range { role: Role::Indices, geometry: 0, start: 0x80_0000, asked: 600, reach: 600 },
        ]
    );
    assert!(decoded_ranges(&ranges, &[AccelGeometry::Triangles(triangles(R16_UINT))]).is_empty());
}

#[test]
fn a_decoded_geometry_reads_the_sources_and_then_the_outputs() {
    let mut before = triangles(R16_UINT);
    before.decode = AccelDecode {
        positions: Some(AccelQuantized { vertices: 0x20_0080, stride: 8, header: 0x20_0000 }),
        indices: Some(AccelPacked { buffer: 0x30_0000, flip: false }),
    };
    let ranges = geometry_ranges(&[AccelGeometry::Triangles(before)]);
    let roles: Vec<(Role, u64, u64)> = ranges.iter().map(|r| (r.role, r.start, r.asked)).collect();
    assert_eq!(
        roles,
        [(Role::VertexHeader, 0x20_0000, 128), (Role::Vertices, 0x20_0080, 8000), (Role::PackedIndices, 0x30_0000, 412)]
    );
    let after = decoded_ranges(&ranges, &[AccelGeometry::Triangles(triangles(R16_UINT))]);
    let roles: Vec<(Role, u64, u64)> = after.iter().map(|r| (r.role, r.start, r.asked)).collect();
    assert_eq!(roles, [(Role::DecodedVertices, 0x10_0000, 12_000), (Role::DecodedIndices, 0x80_0000, 600)]);
}

#[test]
fn a_page_is_inside_past_or_out_of_reach() {
    let vertices = Range::vertices(Role::Vertices, 0, 0x10_0000, 1024, 12, Some(R16_UINT));
    assert_eq!(vertices.place(0x10_2000), Some(Place::Inside));
    assert_eq!(vertices.place(0x10_3000), Some(Place::Past(0)));
    assert_eq!(vertices.place(0xF_F000), None);
    assert_eq!(vertices.place(0x10_0000 + PAST + 0x3000), None);
    // A 32-bit index reaches much further.
    let wide = Range::vertices(Role::Vertices, 0, 0x10_0000, 1024, 12, Some(42));
    assert_eq!(wide.place(0x4000_0000), Some(Place::Past(0x4000_0000 - 0x10_3000)));
}

#[test]
fn the_report_names_the_build_of_the_fault_and_counts_the_lists() {
    let mut watch = Watch::default();
    let mut add = |kind, list, frame, order, start| {
        let ranges = vec![Range::plain(Role::Vertices, 3, start, 0x1000), Range::plain(Role::Result, 0, start + 0x100_0000, 0x1000)];
        watch.events.push_back(Event { kind, list, frame, order, ranges });
        watch.order = order;
    };
    add(Kind::Build, 0xA0, 7, 1, 0x1000_0000);
    add(Kind::Update, 0xA0, 7, 2, 0x2000_0000);
    add(Kind::TopLevel, 0xB0, 8, 3, 0x3000_0000);
    let told = report(&watch, Some(0x2000_0000));
    assert_eq!(told[0].contains("vertices and indices not asked"), !cfg!(feature = "diagnostics"), "{told:#?}");
    assert!(told[1].contains("page fault at 0x20000000: 1 recorded ranges"), "{told:#?}");
    assert!(told[2].contains("inside Vertices of geometry 3 at 0x20000000 (4096 B), Update of 0x21000000, list=0xa0 frame=7 order=2"), "{told:#?}");
    assert!(told[3].contains("list=0xb0 frame=8: 0 builds, 0 updates, 0 rehydrates, 0 copies, 1 top-level, order 3..3"), "{told:#?}");
    assert!(told[4].contains("list=0xa0 frame=7: 1 builds, 1 updates"), "{told:#?}");
    assert!(report(&watch, None)[1].contains("no fault address"));
}

#[test]
fn a_copy_is_told_when_its_source_was_built_again_within_two_frames() {
    let mut watch = Watch::default();
    watch.written.insert(0x1000, 10);
    assert_eq!(rebuilt_since(&watch, 0x1000, 10), Some(0));
    assert_eq!(rebuilt_since(&watch, 0x1000, 11), Some(1));
    assert_eq!(rebuilt_since(&watch, 0x1000, 12), None);
    assert_eq!(rebuilt_since(&watch, 0x2000, 10), None);
}
