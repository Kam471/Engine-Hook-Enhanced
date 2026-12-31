//! Which textures a round moves (module `compact`), and its line: no device.
//! The moves themselves are in `tests_move.rs`, on the software adapter.

use super::*;

const MIB: u64 = 1 << 20;

/// A texture of `own` MiB in block `block`, which has `used` MiB in use; a
/// block from 100 on is one of the movable textures' own.
fn in_block(block: u32, used: u64, own: u64) -> BlockUse {
    BlockUse { block: (2, block, 1), movable: block >= 100, used: used * MIB, size: 64 * MIB, own: own * MIB }
}

#[test]
fn a_round_takes_the_blocks_that_can_empty_the_emptiest_first() {
    let candidates = [
        // Block 1: 12 MiB in use, all of it two textures that can move.
        (0, in_block(1, 12, 8)),
        (1, in_block(1, 12, 4)),
        // Block 2: 6 MiB, one texture: the emptiest.
        (2, in_block(2, 6, 6)),
        // Block 3: 20 MiB in use, 5 of them a texture that can move: something else keeps it.
        (3, in_block(3, 20, 5)),
        // Block 4: more than half full.
        (4, in_block(4, 40, 40)),
        // Block 5: exactly half.
        (5, in_block(5, 32, 32)),
    ];
    let found = round(&candidates);
    assert_eq!(found.order, [2, 0, 1, 5]);
    assert_eq!((found.sparse, found.can_empty), (4, 3));
    assert_eq!(round(&[]), Round::default());
}

/// A block of the movable textures' own: what else lies in it is another
/// slot's texture, so its candidates go whatever else is there.
#[test]
fn a_block_of_their_own_empties_whatever_else_lies_in_it() {
    let candidates = [
        // Block 100: 20 MiB in use, 5 of them a texture at rest now.
        (0, in_block(100, 20, 5)),
        // Block 3: the same among textures nothing can move.
        (1, in_block(3, 20, 5)),
        // Block 101: of their own, but more than half full.
        (2, in_block(101, 40, 5)),
        // Block 102: the emptiest, two textures of 3 MiB in 10.
        (3, in_block(102, 10, 3)),
        (4, in_block(102, 10, 3)),
    ];
    let found = round(&candidates);
    assert_eq!(found.order, [3, 4, 0]);
    assert_eq!((found.sparse, found.can_empty), (3, 2));
}

#[test]
fn the_line_says_what_was_moved_and_what_could_be() {
    let figures = Figures { moved: 310, bytes: 96 * MIB, no_place: 4, sparse: 41, can_empty: 39, own: 840 * MIB, others: 520 * MIB };
    assert_eq!(
        text(&figures),
        "compaction: 310 streamed textures of 96 MiB moved to fuller blocks since the last line, 4 copies found no fuller block; \
         at the last look 41 blocks with such textures were at most half full and 39 of them can empty; \
         their own heaps 840 MiB, the other texture heaps 520 MiB"
    );
}
