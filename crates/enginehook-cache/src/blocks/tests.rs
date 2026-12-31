use super::*;

/// Bytes that shrink; every seventh stretch of 64 KiB does not.
fn image(len: usize) -> Vec<u8> {
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut noise = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 32) as u8
    };
    (0..len).map(|i| if i >> 16 & 7 == 6 { noise() } else { (i * 31 ^ i >> 9) as u8 & 0x3F }).collect()
}

/// Records of 16 bytes like a vertex's, and of 8 like a BC1 block's: bytes that
/// shrink more in the one order and in the other.
fn made_for(order: Order, len: usize) -> Vec<u8> {
    let mut state = 0x9E37_79B9_u32;
    let mut noise = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 24) as u8
    };
    let record = |i: usize, noise: &mut dyn FnMut() -> u8| -> Vec<u8> {
        match order {
            // High bytes that repeat between low ones that do not.
            Order::Bytes16 => (0..16u8).map(|at| if at % 2 == 0 { noise() } else { ((i >> 9) as u8).wrapping_add(at) }).collect(),
            // Few colours, indices without a pattern.
            _ => [((i >> 6) as u32).wrapping_mul(0x0101_0203), u32::from_le_bytes(std::array::from_fn(|_| noise()))].map(u32::to_le_bytes).concat(),
        }
    };
    let mut out: Vec<u8> = (0..len / 8 + 1).flat_map(|i| record(i, &mut noise)).collect();
    out.truncate(len);
    out
}

fn whole(unit: &[u8]) -> Result<Vec<u8>, Refusal> {
    let blocks = Blocks::of(unit)?;
    let (mut out, mut room) = (vec![0xAA; blocks.raw_len()], vec![0u8; blocks.room()]);
    let mut from = 0;
    for at in 0..blocks.count() {
        let range = blocks.raw(at);
        assert_eq!(range.start, from);
        from = range.end;
        blocks.unpack(at, &mut room, &mut out[range])?;
    }
    assert_eq!(from, out.len());
    Ok(out)
}

#[test]
fn units_of_every_size_come_back() {
    for block in [64 << 10, 128 << 10, 256 << 10] {
        for len in [1, 15, 4096, block - 1, block, block + 1, 3 * block, (1 << 20) + 77] {
            let raw = image(len);
            let unit = encode_blocks(&raw, block, Order::Plain).unwrap();
            assert_eq!(Blocks::of(&unit).unwrap().count(), len.div_ceil(block));
            assert!(whole(&unit).unwrap() == raw, "{block} {len}");
        }
    }
    assert_eq!(encode_blocks(&[], BLOCK, Order::Plain), Err(UNIT_SIZE));
    assert_eq!(encode_blocks(&[1], 32 << 10, Order::Plain), Err(UNIT_SIZE));
    assert_eq!(encode_blocks(&[1], (64 << 10) + 1, Order::Plain), Err(UNIT_SIZE));
}

/// The order a unit may gain from is taken when it does, is in the header, and
/// every length comes back whatever its order.
#[test]
fn an_order_is_taken_only_where_it_wins() {
    for order in [Order::Bytes16, Order::Halves8] {
        for len in [1, 7, 8, 15, 33, 4097, BLOCK, BLOCK + 5, 3 * BLOCK + 4111] {
            let raw = made_for(order, len);
            let (plain, unit) = (encode_blocks(&raw, BLOCK, Order::Plain).unwrap(), encode_blocks(&raw, BLOCK, order).unwrap());
            assert!(whole(&plain).unwrap() == raw && whole(&unit).unwrap() == raw, "{order:?} {len}");
            assert_eq!(Blocks::of(&plain).unwrap().order(), Order::Plain);
            if len >= 4097 {
                assert_eq!(Blocks::of(&unit).unwrap().order(), order, "{len}");
                assert!(unit.len() * 10 < plain.len() * 9, "{order:?} {len}: {} against {}", unit.len(), plain.len());
            }
        }
        // Text gains from none.
        let text = "the quick brown fox jumps over the lazy dog, ".repeat(900).into_bytes();
        assert_eq!(Blocks::of(&encode_blocks(&text, BLOCK, order).unwrap()).unwrap().order(), Order::Plain);
    }
}

/// A block that does not shrink is there as it is, in its own order even in a unit
/// of another, and is copied without the room.
#[test]
fn noise_is_stored_as_it_is() {
    let mut raw = made_for(Order::Bytes16, 1 << 16);
    raw.extend_from_slice(&image(7 << 16)[6 << 16..]);
    let unit = encode_blocks(&raw, 64 << 10, Order::Bytes16).unwrap();
    assert!(unit.ends_with(&raw[1 << 16..]));
    let blocks = Blocks::of(&unit).unwrap();
    assert_eq!(blocks.order(), Order::Bytes16);
    let (mut room, mut out) = (vec![0xAAu8; blocks.room()], vec![0; 1 << 16]);
    blocks.unpack(1, &mut room, &mut out).unwrap();
    assert!(out == raw[1 << 16..] && room.iter().all(|&b| b == 0xAA));
}

/// LZ4 itself takes a good part of the damaged streams and gives other bytes: only
/// the checksums stand between them and the title, in every order.
#[test]
fn a_changed_byte_a_cut_and_a_wrong_table_are_refused() {
    for order in [Order::Plain, Order::Bytes16, Order::Halves8] {
        let raw = made_for(order, (64 << 10) + 900);
        let unit = encode_blocks(&raw, 64 << 10, order).unwrap();
        assert_eq!(Blocks::of(&unit).unwrap().order(), order);
        refuses_every_damage(&unit);
    }
}

fn refuses_every_damage(unit: &[u8]) {
    let step = (unit.len() / 3000).max(1);
    for at in (0..HEADER + 2 * RECORD).chain((HEADER + 2 * RECORD..unit.len()).step_by(step)) {
        let mut bad = unit.to_vec();
        bad[at] ^= 0x10;
        assert_eq!(whole(&bad), Err(CACHE_ENTRY_CORRUPT), "byte {at}");
    }
    for len in [0, 1, HEADER - 1, HEADER, HEADER + RECORD, unit.len() - 1] {
        assert_eq!(Blocks::of(&unit[..len]).err(), Some(CACHE_ENTRY_CORRUPT), "cut at {len}");
    }
    let mut longer = unit.to_vec();
    longer.push(0);
    assert_eq!(Blocks::of(&longer).err(), Some(CACHE_ENTRY_CORRUPT));
    // Tables whose own check is right: an end that goes back, a block longer
    // than its unpacked bytes, a length no table of this size has.
    let forged = |change: &dyn Fn(&mut [u8])| {
        let mut bad = unit.to_vec();
        change(&mut bad);
        let sum = head_check(&bad[..HEADER + 2 * RECORD]);
        bad[CHECK_AT..HEADER].copy_from_slice(&sum.to_le_bytes());
        Blocks::of(&bad).err()
    };
    assert_eq!(forged(&|_| ()), None);
    assert_eq!(forged(&|b| b[ORDER_AT] = 3), Some(ORDER_UNKNOWN));
    assert_eq!(forged(&|b| b[0] = CODEC + 1), Some(CODEC_UNKNOWN));
    assert_eq!(forged(&|b| b[3] = 1), Some(CACHE_ENTRY_CORRUPT));
    let second = HEADER + RECORD;
    assert_eq!(forged(&|b| b[second..second + 4].copy_from_slice(&1u32.to_le_bytes())), Some(CACHE_ENTRY_CORRUPT));
    assert_eq!(forged(&|b| b[HEADER..HEADER + 4].copy_from_slice(&u32::MAX.to_le_bytes())), Some(CACHE_ENTRY_CORRUPT));
    assert_eq!(forged(&|b| b[4..8].copy_from_slice(&u32::MAX.to_le_bytes())), Some(CACHE_ENTRY_CORRUPT));
}

/// Bytes that pass every check but are no stream of the codec stay within their
/// room, and nothing of them goes on.
#[test]
fn no_block_writes_outside_its_room() {
    let noise = image(7 << 16)[6 << 16..].to_vec();
    let mut unit = encode_blocks(&image(64 << 10), 64 << 10, Order::Plain).unwrap();
    let table = HEADER + RECORD;
    let len = unit.len() - table;
    unit[table..].copy_from_slice(&noise[..len]);
    let sum = check(&unit[table..]);
    unit[HEADER + 4..table].copy_from_slice(&sum.to_le_bytes());
    let head = head_check(&unit[..table]);
    unit[CHECK_AT..HEADER].copy_from_slice(&head.to_le_bytes());
    let blocks = Blocks::of(&unit).unwrap();
    let mut room = vec![0xAAu8; blocks.room() + 64];
    let mut out = vec![0xAAu8; blocks.raw_len()];
    assert_eq!(blocks.unpack(0, &mut room, &mut out).err(), Some(lz4::DECODE_FAILED));
    assert!(room[blocks.room()..].iter().chain(&out).all(|&b| b == 0xAA));
}

/// Not a check: what the parts of a block cost, one thread, normal memory: the whole,
/// its checksum alone, and an order's undo alone.
#[test]
#[ignore = "a measure"]
fn what_a_block_costs() {
    const BLOCKS: usize = 64;
    let speed = |bytes: usize, work: &mut dyn FnMut()| {
        let best = (0..15).map(|_| { let from = std::time::Instant::now(); work(); from.elapsed() }).min().unwrap();
        bytes as f64 / best.as_secs_f64() / 1e9
    };
    for (order, name) in [(Order::Bytes16, "bytes16"), (Order::Halves8, "halves8")] {
        let raw = made_for(order, BLOCKS * BLOCK);
        let (mut room, mut out) = (vec![0u8; BLOCK], vec![0u8; raw.len()]);
        for take in [Order::Plain, order] {
            let unit = encode_blocks(&raw, BLOCK, take).unwrap();
            let blocks = Blocks::of(&unit).unwrap();
            let all = speed(raw.len(), &mut || (0..BLOCKS).for_each(|at| blocks.unpack(at, &mut room, &mut out[blocks.raw(at)]).unwrap()));
            let sums = speed(unit.len(), &mut || (0..BLOCKS).for_each(|at| assert_ne!(check(&unit[if at == 0 { 0 } else { blocks.end(at - 1) }..blocks.end(at)]), 1)));
            println!("{name} taken={take:?}: {:.3} of the size, unpacks {all:.1} GB/s, checksum {sums:.1} GB/s of the stored", unit.len() as f64 / raw.len() as f64);
        }
        let lanes: Vec<_> = raw.chunks(BLOCK).map(|part| order.apply(part)).collect();
        let undo = speed(raw.len(), &mut || lanes.iter().zip(out.chunks_mut(BLOCK)).for_each(|(lanes, out)| order.undo(lanes, out)));
        let copy = speed(raw.len(), &mut || lanes.iter().zip(out.chunks_mut(BLOCK)).for_each(|(lanes, out)| Order::Plain.undo(lanes, out)));
        println!("{name}: undo {undo:.1} GB/s, a copy {copy:.1} GB/s");
    }
}
