//! What the card writes (render targets, depth, unordered textures and
//! buffers), by shape: for the minute's memory lines and every stop.
//!
//! These heaps are the largest holder on the card and nothing streams them: a
//! play log of a 10 GiB card had 3.9 GiB of them from the first frame of the
//! world to the last. `card memory by kind` says how much; this says of what,
//! so that a size the title asks for and no pass needs can be seen.
//!
//! A walk of the book in batches that hold one shard for a moment
//! ([`enginehook_core::resources::ResourceBook::try_for_each_batched`]), on the
//! heap reserve thread at the first of the minute's lines and every fifth
//! after, and on a stop's thread, where a busy shard ends it at once. A view has no memory of its own and is left
//! out.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::time::Duration;

use enginehook_core::resources::{Origin, PlanSummary};
use enginehook_d3d12::resource::alloc::HeapCategory;

/// The shapes listed, largest first.
const SHAPES_MOST: usize = 48;
/// The creators listed, largest first.
const CREATORS_MOST: usize = 8;
/// As the breakdown's walk (`memory_report`).
const BATCH: usize = 512;
const BUSY_TRIES: u32 = 64;
const BUSY_PAUSE: Duration = Duration::from_micros(100);

/// The sizes the resources are counted by, in MiB: under the first, then
/// under each next one, then the rest.
const SIZES_MIB: [u64; 4] = [1, 4, 16, 64];
const SIZE_NAMES: [&str; SIZES_MIB.len() + 1] = ["under 1 MiB", "1 to 4", "4 to 16", "16 to 64", "64 and more"];

/// Which of the sizes `bytes` is counted under.
fn size_of(bytes: u64) -> usize {
    SIZES_MIB.iter().position(|under| bytes >> 20 < *under).unwrap_or(SIZES_MIB.len())
}

/// Names the line to the memory reader.
pub(super) fn register() {
    enginehook_d3d12::machine::memory::memory_watch::name_written(line);
}

/// The line as the book is now; `None` before a device or while the book stays busy.
pub(super) fn line() -> Option<String> {
    walked(BUSY_TRIES)
}

/// The same for a stop, which never waits: a busy shard ends the walk.
pub(super) fn at_stop() -> Option<String> {
    walked(0)
}

/// What the walk found: count and bytes by shape, by creator and by size.
#[derive(Default)]
struct Found {
    shapes: HashMap<String, (u64, u64)>,
    creators: HashMap<Origin, (u64, u64)>,
    sizes: [(u64, u64); SIZES_MIB.len() + 1],
}

impl Found {
    fn add(&mut self, plan: PlanSummary, origin: Origin, bytes: u64) {
        for (count, total) in [self.shapes.entry(plan.to_string()).or_default(), self.creators.entry(origin).or_default(), &mut self.sizes[size_of(bytes)]] {
            *count += 1;
            *total += bytes;
        }
    }
}

fn walked(tries: u32) -> Option<String> {
    let owner = super::owner()?;
    let mut found = Found::default();
    let copy = |view: enginehook_core::resources::EntryView<'_, enginehook_d3d12::resource::HostResource>| {
        let placement = view.host.placement(view.plan);
        let written = matches!(placement.key.category, Some(HeapCategory::Written | HeapCategory::RtDs | HeapCategory::Msaa));
        (written && view.created != 0).then(|| (PlanSummary::of(view.plan), view.origin, placement.gpu_bytes))
    };
    let add = |entry: Option<(PlanSummary, Origin, u64)>| {
        if let Some((plan, origin, bytes)) = entry {
            found.add(plan, origin, bytes);
        }
    };
    owner.book().try_for_each_batched(BATCH, tries, BUSY_PAUSE, copy, add).ok()?;
    let rows = |map: Vec<(String, (u64, u64))>| map.into_iter().map(|(name, (count, bytes))| (name, count, bytes)).collect();
    Some(text(
        rows(found.shapes.into_iter().collect()),
        rows(found.creators.into_iter().map(|(origin, tally)| (origin.to_string(), tally)).collect()),
        &found.sizes,
    ))
}

/// The largest `most` of `rows` as ` 2 x name = 56;` and the bytes of the others.
fn listed(out: &mut String, mut rows: Vec<(String, u64, u64)>, most: usize) {
    // Largest first; the name decides between equals, so the line is the same every time.
    rows.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    for (name, count, bytes) in rows.iter().take(most) {
        let _ = write!(out, " {count} x {name} = {};", bytes >> 20);
    }
    let rest: u64 = rows.iter().skip(most).map(|row| row.2).sum();
    let _ = write!(out, " the rest {}", rest >> 20);
}

/// The line from what was found (pure: tested without a device).
fn text(shapes: Vec<(String, u64, u64)>, creators: Vec<(String, u64, u64)>, sizes: &[(u64, u64)]) -> String {
    let (count, bytes) = shapes.iter().fold((0, 0), |(count, bytes), shape| (count + shape.1, bytes + shape.2));
    let mut out = format!("what the card writes, MiB: {} in {count} resources; by size:", bytes >> 20);
    for (name, (count, bytes)) in SIZE_NAMES.iter().zip(sizes) {
        let _ = write!(out, " {name} {count} = {},", bytes >> 20);
    }
    out.pop();
    out.push_str("; by creator:");
    listed(&mut out, creators, CREATORS_MOST);
    out.push_str("; the largest shapes:");
    listed(&mut out, shapes, SHAPES_MOST);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 1 << 20;

    #[test]
    fn the_line_sums_by_size_and_creator_and_lists_the_largest_shapes_first() {
        let mut shapes = vec![
            ("texture fmt=10 2560x1440x1 mips=1 gpu-only".to_owned(), 6, 6 * 28 * MIB),
            ("texture fmt=40 4096x4096x4 mips=1 gpu-only".to_owned(), 1, 256 * MIB),
            ("buffer 0x1000000 bytes stride=0 gpu-only".to_owned(), 2, 32 * MIB),
        ];
        let creators = vec![("texture/native.rs:146".to_owned(), 7, 424 * MIB), ("buffer/native.rs:264 [funnel]".to_owned(), 2, 32 * MIB)];
        let sizes = [(0, 0), (0, 0), (0, 0), (8, 200 * MIB), (1, 256 * MIB)];
        assert_eq!(
            text(shapes.clone(), creators.clone(), &sizes),
            "what the card writes, MiB: 456 in 9 resources; \
             by size: under 1 MiB 0 = 0, 1 to 4 0 = 0, 4 to 16 0 = 0, 16 to 64 8 = 200, 64 and more 1 = 256; \
             by creator: 7 x texture/native.rs:146 = 424; 2 x buffer/native.rs:264 [funnel] = 32; the rest 0; \
             the largest shapes: 1 x texture fmt=40 4096x4096x4 mips=1 gpu-only = 256; \
             6 x texture fmt=10 2560x1440x1 mips=1 gpu-only = 168; \
             2 x buffer 0x1000000 bytes stride=0 gpu-only = 32; the rest 0"
        );
        for i in 0..60 {
            shapes.push((format!("texture fmt=2 {i}x1x1 mips=1 gpu-only"), 1, MIB));
        }
        let line = text(shapes, creators, &sizes);
        assert!(line.starts_with("what the card writes, MiB: 516 in 69 resources;"), "{line}");
        assert!(line.ends_with("; the rest 15"), "{line}");
    }

    #[test]
    fn a_resource_is_counted_under_its_size() {
        let of = |mib: u64| size_of(mib * MIB + 1);
        assert_eq!([0, 1, 3, 4, 15, 16, 63, 64, 500].map(of), [0, 1, 1, 2, 2, 3, 3, 4, 4]);
        assert_eq!(size_of(0), 0);
    }
}
