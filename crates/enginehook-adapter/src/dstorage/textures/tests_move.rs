//! A texture moved to a fuller block (module `compact`), on the software
//! adapter with the engine's tables in plain memory: the slot ends on a copy
//! of the same levels, the block it left has nothing in it, and a move that
//! finds no fuller block leaves everything as it was.

use enginehook_contract::progress::now_ms;

use super::*;
use crate::dstorage::textures::compact::{self, COOL_MS};
use crate::dstorage::textures::residency::unbook;

/// The bytes in use in the texture blocks.
fn used(e: &Engine) -> u64 {
    let (rows, _) = e.owner().backend().allocator().stats();
    let textures = |row: &&enginehook_d3d12::resource::alloc::CategoryStats| {
        use enginehook_d3d12::resource::alloc::{HeapCategory, HeapKind};
        row.class == Some(HeapKind::Default) && matches!(row.category, Some(HeapCategory::Textures | HeapCategory::Movable))
    };
    rows.iter().filter(textures).map(|row| row.used_bytes).sum()
}

/// Collects until the texture blocks hold `bytes`: a released texture keeps
/// its range until a collect, and the release thread gives it back after that.
fn settle(e: &Engine, bytes: u64) {
    for _ in 0..5000 {
        e.alive();
        if used(e) == bytes {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    panic!("{} bytes in the texture blocks, not {bytes}", used(e));
}

/// A texture of 8 MiB that only fills a block: 2048 x 1024, one level. Eight
/// of them are a block, so a test makes a few textures and not hundreds.
fn filler() -> TexturePlan {
    let mut plan = plan();
    plan.shape = TextureShape { dimension: Dimension::Texture2D, width: 2048, height: 1024, depth_or_array: 1, mips: 1, samples: 1 };
    plan
}

/// Fillers booked until one comes to lie in another block than the first:
/// that block is full then. The last one is given back. Answers them and the
/// bytes of one.
fn a_full_block(e: &Engine) -> (Vec<(Key, usize)>, u64) {
    let owner = e.owner();
    let mut held = vec![book_chain(owner, &filler(), 0).unwrap()];
    let first = compact::block_of(owner, held[0].0).expect("a pool block");
    loop {
        let (key, raw) = book_chain(owner, &filler(), 0).unwrap();
        if compact::block_of(owner, key).expect("a pool block").block != first.block {
            unbook(owner, key, raw);
            settle(e, held.len() as u64 * first.own);
            return (held, first.own);
        }
        held.push((key, raw));
        assert!(held.len() < 64, "a block that never fills");
    }
}

/// A texture at rest whose slot names every level: it gave up nothing.
fn at_rest(e: &mut Engine, slot: usize) -> (Record, Current) {
    let found = e.lowered(slot, STREAMS as u8);
    assert_eq!((e.owner().book().given_up_bytes(), e.owner().book().given_up_len().0), (0, 0), "nothing is held for nobody");
    found
}

#[test]
fn a_texture_alone_in_a_sparse_block_moves_to_a_fuller_one() {
    let mut e = Engine::new();
    let (mut others, filler) = a_full_block(&e);
    let full = compact::block_of(e.owner(), others[0].0).unwrap().block;
    // The next texture finds no room there: it lies alone in another block.
    let (record, now) = at_rest(&mut e, 0);
    let from = compact::block_of(e.owner(), now.key).unwrap();
    assert!(from.block != full && from.others() == 0);
    // The title drops one of the full block: a hole.
    let (key, raw) = others.pop().unwrap();
    unbook(e.owner(), key, raw);
    settle(&e, others.len() as u64 * filler + from.own);
    // The test's own upload of the levels has landed before they are read.
    e.copies_done();
    let levels = e.read(now.raw, 0, 0);
    assert!(levels[0].iter().any(|&b| b != levels[0][0]), "the levels hold something");

    assert_eq!(compact::start(e.owner(), now_ms()), 1);
    assert_eq!(compact::start(e.owner(), now_ms()), 0, "one round at a time");
    while make_some(e.owner()) {}
    let made = e.owner().book().made_shrinks(SLOTS);
    assert_eq!(made.len(), 1);
    let new = made[0].1;
    let to = compact::block_of(e.owner(), new.key).unwrap();
    assert_eq!(to.block, full, "a hole of the fuller block");
    assert_eq!(named(&record), now.raw, "the slot keeps its texture until the block's exchange");

    e.copies_done();
    assert_eq!(e.exchange(), Ok(1));
    assert_eq!(named(&record), new.raw);
    assert_eq!(deferred(), [now.raw], "the old one goes to the engine's deferred release");
    assert_eq!(e.read(new.raw, 0, 0), levels, "the same levels");
    e.texture(new.key, |t| assert_eq!(t.resident().content(), Some(ASSET)));
    let filed = e.owner().book().listed();
    assert_eq!(filed.iter().map(|l| (l.key, l.bytes, l.want)).collect::<Vec<_>>(), [(new.key, 0, 0)], "the copy is filed in its place: it can be moved again");
    assert_eq!(compact::start(e.owner(), now_ms()), 0, "but it lies in the fuller block now");

    // The engine lets go of the old one, and on a full card nothing dropped is
    // kept: all that is left lies in the fuller block.
    e.release(now.raw);
    e.owner().book().bound_retained(enginehook_core::budget::Rooms::NONE).unwrap();
    settle(&e, others.len() as u64 * filler + to.own);
    assert_eq!(compact::block_of(e.owner(), new.key).unwrap().used, others.len() as u64 * filler + to.own);
    for (key, raw) in others {
        unbook(e.owner(), key, raw);
    }
    e.release(new.raw);
}

#[test]
fn without_a_fuller_block_the_texture_stays_and_is_left_alone_a_while() {
    let mut e = Engine::new();
    let (record, now) = at_rest(&mut e, 0);
    let before = now_ms();
    assert_eq!(compact::start(e.owner(), before), 1, "alone in its block: it could empty");
    while make_some(e.owner()) {}
    assert_eq!(e.owner().book().made_len(), 0, "the only hole is in its own block");
    assert_eq!((named(&record), deferred()), (now.raw, vec![]));
    assert_eq!(e.owner().book().given_up_len(), (0, 0), "nothing is on its way");
    assert_eq!(e.owner().book().listed().len(), 1, "it stays filed");
    // The copy that found no place is gone with the next collect, as in play.
    let own = compact::block_of(e.owner(), now.key).unwrap().own;
    settle(&e, own);
    assert_eq!(compact::start(e.owner(), now_ms()), 0, "and is left alone");
    assert_eq!(compact::start(e.owner(), now_ms() + COOL_MS + 1), 1, "until the holes may have changed");
    while make_some(e.owner()) {}
    // The test's own upload of the levels must have landed before the device goes.
    e.copies_done();
    e.release(now.raw);
}

#[test]
fn a_change_of_the_slot_ends_a_move_like_a_shrink() {
    let mut e = Engine::new();
    let (mut others, filler) = a_full_block(&e);
    let (record, now) = at_rest(&mut e, 0);
    let from = compact::block_of(e.owner(), now.key).unwrap();
    let (key, raw) = others.pop().unwrap();
    unbook(e.owner(), key, raw);
    settle(&e, others.len() as u64 * filler + from.own);
    assert_eq!(compact::start(e.owner(), now_ms()), 1);
    while make_some(e.owner()) {}
    assert_eq!(e.owner().book().made_len(), 1);
    // The slot is lowered before the block's exchange: a block entry files it anew.
    e.state(0, 1);
    e.list(0, &record, now, 1);
    e.copies_done();
    assert_eq!(e.exchange(), Ok(0));
    assert_eq!((named(&record), deferred()), (now.raw, vec![]), "the slot keeps its texture");
    assert_eq!(e.owner().book().made_len(), 0, "and the copy went back");
    for (key, raw) in others {
        unbook(e.owner(), key, raw);
    }
    e.release(now.raw);
}

/// As in play: a streamed slot's texture lies in the blocks of its own kind,
/// apart from the textures the title made itself.
#[test]
fn a_streamed_slot_s_texture_lies_among_its_own_kind() {
    let e = Engine::new();
    let (other, other_raw) = book_chain(e.owner(), &plan(), 0).unwrap();
    STREAMED.set(true);
    let (slot, slot_raw) = book_chain(e.owner(), &plan(), 0).unwrap();
    let (theirs, own) = (compact::block_of(e.owner(), other).unwrap(), compact::block_of(e.owner(), slot).unwrap());
    assert!(own.movable && !theirs.movable);
    assert_ne!(own.block.0, theirs.block.0, "another pool");
    assert_eq!((own.others(), theirs.others()), (0, 0), "neither keeps the other's block");
    unbook(e.owner(), other, other_raw);
    unbook(e.owner(), slot, slot_raw);
}

/// The play log this is for: blocks at most half full, each with something in
/// it that could not be moved just then. In a block of their own that is
/// another slot's texture, and the one at rest goes.
#[test]
fn a_sparse_block_of_their_own_is_left_whatever_else_lies_in_it() {
    STREAMED.set(true);
    let mut e = Engine::new();
    let (mut others, filler) = a_full_block(&e);
    let full = compact::block_of(e.owner(), others[0].0).unwrap().block;
    // Two textures in the next block: one of a slot that is not filed, one at rest.
    let (unfiled, unfiled_raw) = book_chain(e.owner(), &plan(), 0).unwrap();
    let (record, now) = at_rest(&mut e, 0);
    let from = compact::block_of(e.owner(), now.key).unwrap();
    assert!(from.movable && from.block != full);
    assert_eq!(compact::block_of(e.owner(), unfiled).unwrap().block, from.block);
    assert_eq!(from.others(), from.own, "something else lies in its block");
    let (key, raw) = others.pop().unwrap();
    unbook(e.owner(), key, raw);
    settle(&e, others.len() as u64 * filler + 2 * from.own);

    assert_eq!(compact::start(e.owner(), now_ms()), 1);
    while make_some(e.owner()) {}
    let made = e.owner().book().made_shrinks(SLOTS);
    assert_eq!(made.len(), 1);
    let new = made[0].1;
    let to = compact::block_of(e.owner(), new.key).unwrap();
    assert!(to.movable && to.block == full, "a hole of the fuller block of their own");
    e.copies_done();
    assert_eq!(e.exchange(), Ok(1));
    assert_eq!((named(&record), deferred()), (new.raw, vec![now.raw]));

    e.release(now.raw);
    e.owner().book().bound_retained(enginehook_core::budget::Rooms::NONE).unwrap();
    unbook(e.owner(), unfiled, unfiled_raw);
    for (key, raw) in others {
        unbook(e.owner(), key, raw);
    }
    e.release(new.raw);
}

/// A texture made shorter is at rest too: the exchange files what it left in
/// the slot, with nothing given up.
#[test]
fn the_shorter_texture_of_a_shrink_is_filed_for_a_move() {
    let mut e = Engine::new();
    let (_record, now) = e.lowered(0, 1);
    let made = e.shrink();
    assert_eq!(made.len(), 1);
    e.copies_done();
    assert_eq!(e.exchange(), Ok(1));
    let new = made[0].1;
    assert_eq!(e.owner().book().given_up_len(), (0, 0), "nothing is held for nobody any more");
    let filed = e.owner().book().listed();
    assert_eq!(filed.iter().map(|l| (l.key, l.bytes, l.want)).collect::<Vec<_>>(), [(new.key, 0, STREAMS - 1)]);
    assert_eq!(deferred(), [now.raw]);
    e.release(now.raw);
    e.release(new.raw);
    assert_eq!(e.owner().book().listed().len(), 0, "released with its record");
}
