use super::*;
use windows::Win32::Graphics::Direct3D12::{D3D12_RESIDENCY_PRIORITY_MAXIMUM, D3D12_RESIDENCY_PRIORITY_NORMAL};

const GIB: u64 = 1 << 30;

fn segment(budget: u64, usage: u64) -> MemorySegment {
    MemorySegment {
        budget,
        usage,
        ..Default::default()
    }
}

fn video(local: MemorySegment, shared: MemorySegment) -> VideoMemory {
    VideoMemory { local, shared }
}

#[test]
fn the_budget_percentage_and_free_bytes_follow_the_card_segment() {
    let memory = video(segment(10 * GIB, 7 * GIB), segment(16 * GIB, 2 * GIB));
    assert_eq!(memory.used_percent(), 70);
    assert_eq!(memory.local_free(), 3 * GIB);
    assert_eq!(video(segment(0, 10), segment(0, 0)).used_percent(), 0);
    assert_eq!(video(segment(10, 20), segment(0, 0)).local_free(), 0);
    assert_eq!(video(segment(10, 12), segment(0, 0)).used_percent(), 120);
}

/// Windows compares priorities as unsigned numbers.
fn rank(holds: Holds, bytes: u64) -> u32 {
    holds.priority(bytes).unwrap_or(D3D12_RESIDENCY_PRIORITY_NORMAL).0 as u32
}

#[test]
fn what_costs_most_over_the_bus_leaves_the_card_last() {
    const MIB: u64 = 1 << 20;
    let order = [
        rank(Holds::Textures, 1024 * MIB),
        rank(Holds::ReadBuffers, 1024 * MIB),
        rank(Holds::Written, 16 * MIB),
        rank(Holds::Written, 64 * MIB),
        rank(Holds::Arena, MIB),
        D3D12_RESIDENCY_PRIORITY_MAXIMUM.0 as u32,
    ];
    assert!(order.is_sorted_by(|a, b| a < b), "{order:x?}");
}

/// The kernel keeps its figures by five classes, and where a value between two
/// of them falls is told nowhere: ours start at one each.
#[test]
fn no_priority_lies_between_two_classes() {
    for holds in [Holds::Arena, Holds::Written, Holds::ReadBuffers, Holds::Textures] {
        for bytes in [0, 8 << 20, 64 << 20, u64::MAX] {
            let class = rank(holds, bytes) & 0xFFFF_0000;
            let known = [D3D12_RESIDENCY_PRIORITY_NORMAL.0 as u32, D3D12_RESIDENCY_PRIORITY_HIGH.0 as u32];
            assert!(known.contains(&class), "{holds:?} {bytes}: {class:x}");
        }
    }
    // The size counts for written memory only.
    assert_eq!(rank(Holds::ReadBuffers, 64 << 20), rank(Holds::ReadBuffers, 0));
}

#[test]
fn written_memory_follows_windows_own_rule() {
    let high = D3D12_RESIDENCY_PRIORITY_HIGH.0 as u32;
    assert_eq!(rank(Holds::Written, 9_999_999), high);
    assert_eq!(rank(Holds::Written, 10_000_000), high + 1);
    assert_eq!(rank(Holds::Written, 64 << 20), high + 6);
    // The size never leaves its 16 bits.
    assert_eq!(rank(Holds::Written, u64::MAX), high + 0xFFFF);
}

#[test]
fn sampled_textures_keep_windows_priority_without_a_call() {
    assert_eq!(Holds::Textures.priority(64 << 20), None);
}

#[test]
fn only_written_card_memory_of_its_own_asks_for_a_priority() {
    use windows::Win32::Graphics::Direct3D12::{
        D3D12_HEAP_TYPE_GPU_UPLOAD, D3D12_HEAP_TYPE_UPLOAD, D3D12_MEMORY_POOL_L0,
        D3D12_MEMORY_POOL_UNKNOWN, D3D12_RESOURCE_FLAG_NONE,
    };
    let bytes = 30_000_000;
    let of = |flags, heap, pool| written_priority(flags, heap, pool, bytes);
    let asked = Holds::Written.priority(bytes);
    assert!(asked.is_some());
    let written = D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET;
    for flags in [written, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS] {
        assert_eq!(of(flags, D3D12_HEAP_TYPE_DEFAULT, D3D12_MEMORY_POOL_UNKNOWN), asked);
    }
    assert_eq!(of(written, D3D12_HEAP_TYPE_CUSTOM, D3D12_MEMORY_POOL_L1), asked);
    assert_eq!(of(written, D3D12_HEAP_TYPE_CUSTOM, D3D12_MEMORY_POOL_L0), None);
    assert_eq!(of(written, D3D12_HEAP_TYPE_UPLOAD, D3D12_MEMORY_POOL_UNKNOWN), None);
    assert_eq!(of(written, D3D12_HEAP_TYPE_GPU_UPLOAD, D3D12_MEMORY_POOL_UNKNOWN), None);
    assert_eq!(of(D3D12_RESOURCE_FLAG_NONE, D3D12_HEAP_TYPE_DEFAULT, D3D12_MEMORY_POOL_UNKNOWN), None);
}

#[test]
fn a_residency_request_with_no_object_is_refused_by_name() {
    let error = check_objects(Step::ResidencyPriority, 0).unwrap_err();
    assert_eq!(error.name(), "unsupported-shape");
    assert_eq!(error.step(), Step::ResidencyPriority);
    assert!(error.to_string().ends_with("unsupported shape residency-objects-empty"), "{error}");
    assert!(check_objects(Step::ResidencyPriority, 1).is_ok());
}
