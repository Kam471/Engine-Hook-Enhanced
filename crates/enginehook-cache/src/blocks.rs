//! A stored unit of independently packed blocks, so that several threads unpack one
//! unit at once, each checking its own block.
//!
//! Little endian: what packs the blocks ([`CODEC`]), block size as a power of two,
//! the order each block's bytes were put in before packing ([`Order`]), a zero
//! byte, unpacked length (`u32`), checksum of the header and table with this field
//! as zero (`u32`); per block where its bytes end in the data and their checksum
//! (two `u32`); then the data. A block as long as its unpacked bytes is stored
//! as it is, in no other order.

use std::ops::Range;

use enginehook_contract::refusal::Refusal;

use crate::checksum::checksum;
use crate::lz4;
use crate::refusals::CACHE_ENTRY_CORRUPT;

mod order;
pub use order::Order;

/// Unpacked bytes of a block of a unit written now. A unit names its own.
pub const BLOCK: usize = 128 << 10;
/// The block sizes a unit may name, as powers of two.
const SIZES: Range<u8> = 16..19;
const ORDER_AT: usize = 2;
const HEADER: usize = 12;
const CHECK_AT: usize = 8;
const RECORD: usize = 8;

/// What packs the blocks of a unit written now: 1, LZ4. This number, [`pack`]
/// and [`unpack`] are all that knows the codec; another one takes the next number
/// here, and a store may hold units of both once [`unpack`] knows them.
const CODEC: u8 = 1;

/// One block, as [`CODEC`] packs it. Longer than `raw` is allowed.
fn pack(raw: &[u8]) -> Result<Vec<u8>, Refusal> {
    lz4::encode_at(raw, 9)
}

/// Bytes `raw` packs to at the codec's fastest, to compare orders by: on 700 large
/// units the order it picks gives the size that packing each at full strength does.
fn estimate(raw: &[u8]) -> Result<usize, Refusal> {
    Ok(lz4::encode_fast(raw)?.len().min(raw.len()))
}

/// Unpacks a block of [`CODEC`] into the whole of `out`; never reads or writes
/// outside the two, whatever the bytes.
fn unpack(packed: &[u8], out: &mut [u8]) -> Result<(), Refusal> {
    lz4::decode_exact(packed, out)
}

/// No unit can be made of so many bytes, or of blocks of that size.
pub const UNIT_SIZE: Refusal = Refusal::new("stored-unit-size");
/// A unit just packed does not unpack to what it was made of: this PC's memory.
pub const UNIT_DIFFERS: Refusal = Refusal::new("stored-unit-differs");
/// The unit is whole, and packed with a codec this program does not know.
pub const CODEC_UNKNOWN: Refusal = Refusal::new("stored-unit-codec-unknown");
/// The unit is whole, and its bytes are in an order this program does not know.
pub const ORDER_UNKNOWN: Refusal = Refusal::new("stored-unit-order-unknown");

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(std::array::from_fn(|i| b[at + i]))
}

/// The low half of the store's checksum.
fn check(bytes: &[u8]) -> u32 {
    checksum(bytes) as u32
}

/// The check of a unit's header and table: one number of both parts, without
/// the field it is written in.
fn head_check(head: &[u8]) -> u32 {
    check(&head[..CHECK_AT]) ^ check(&head[HEADER..]).rotate_left(1)
}

/// `order` when `raw` packs smaller in it, block by block, else [`Order::Plain`].
fn better(raw: &[u8], block: usize, order: Order) -> Result<Order, Refusal> {
    if order == Order::Plain {
        return Ok(order);
    }
    let (mut plain, mut other) = (0, 0);
    for part in raw.chunks(block) {
        plain += estimate(part)?;
        other += estimate(&order.apply(part))?;
    }
    Ok(if other < plain { order } else { Order::Plain })
}

/// `raw` as a unit of blocks of `block` bytes ([`BLOCK`]), in `order` where that
/// makes it smaller. The unit says which it is; the caller names the order its
/// content may gain from.
pub fn encode_blocks(raw: &[u8], block: usize, order: Order) -> Result<Vec<u8>, Refusal> {
    let log = block.checked_ilog2().unwrap_or(0) as u8;
    let len = u32::try_from(raw.len()).map_err(|_| UNIT_SIZE)?;
    if len == 0 || !block.is_power_of_two() || !SIZES.contains(&log) {
        return Err(UNIT_SIZE);
    }
    let order = better(raw, block, order)?;
    let table = HEADER + raw.len().div_ceil(block) * RECORD;
    let mut out = Vec::with_capacity(table + raw.len() / 2);
    out.extend_from_slice(&[CODEC, log, order as u8, 0]);
    out.extend_from_slice(&len.to_le_bytes());
    out.resize(table, 0);
    for (at, part) in raw.chunks(block).enumerate() {
        let packed = if order == Order::Plain { pack(part)? } else { pack(&order.apply(part))? };
        let bytes = if packed.len() < part.len() { &packed[..] } else { part };
        out.extend_from_slice(bytes);
        let end = u32::try_from(out.len() - table).map_err(|_| UNIT_SIZE)?;
        let record = HEADER + at * RECORD;
        out[record..record + 4].copy_from_slice(&end.to_le_bytes());
        out[record + 4..record + 8].copy_from_slice(&check(bytes).to_le_bytes());
    }
    let sum = head_check(&out[..table]);
    out[CHECK_AT..HEADER].copy_from_slice(&sum.to_le_bytes());
    Ok(out)
}

/// The blocks of a stored unit, its header and table checked.
#[derive(Clone, Copy, Debug)]
pub struct Blocks<'a> {
    table: &'a [u8],
    data: &'a [u8],
    block: usize,
    raw_len: usize,
    order: Order,
}

impl<'a> Blocks<'a> {
    pub fn of(stored: &'a [u8]) -> Result<Self, Refusal> {
        let head = stored.get(..HEADER).ok_or(CACHE_ENTRY_CORRUPT)?;
        if !SIZES.contains(&head[1]) || head[3] != 0 {
            return Err(CACHE_ENTRY_CORRUPT);
        }
        let (block, raw_len) = (1usize << head[1], u32_at(head, 4) as usize);
        let count = raw_len.div_ceil(block);
        let (head, data) = stored.split_at_checked(HEADER + count * RECORD).ok_or(CACHE_ENTRY_CORRUPT)?;
        if count == 0 || head_check(head) != u32_at(head, CHECK_AT) {
            return Err(CACHE_ENTRY_CORRUPT);
        }
        // After the check: a damaged byte is not an unknown number.
        if head[0] != CODEC {
            return Err(CODEC_UNKNOWN);
        }
        let order = Order::of(head[ORDER_AT]).ok_or(ORDER_UNKNOWN)?;
        let unit = Self { table: &head[HEADER..], data, block, raw_len, order };
        let mut before = 0;
        for at in 0..count {
            let end = unit.end(at);
            if end <= before || end - before > unit.raw(at).len() {
                return Err(CACHE_ENTRY_CORRUPT);
            }
            before = end;
        }
        if before != data.len() {
            return Err(CACHE_ENTRY_CORRUPT);
        }
        Ok(unit)
    }

    pub fn count(&self) -> usize {
        self.table.len() / RECORD
    }

    /// Bytes of the whole unit unpacked.
    pub fn raw_len(&self) -> usize {
        self.raw_len
    }

    /// Room that holds any of its blocks unpacked.
    pub fn room(&self) -> usize {
        self.block.min(self.raw_len)
    }

    fn end(&self, at: usize) -> usize {
        u32_at(self.table, at * RECORD) as usize
    }

    /// Where the block `at` lands in the unpacked unit.
    pub fn raw(&self, at: usize) -> Range<usize> {
        at * self.block..((at + 1) * self.block).min(self.raw_len)
    }

    /// The order its packed blocks were put in.
    pub fn order(&self) -> Order {
        self.order
    }

    /// Unpacks the block `at`, checked first, into `out`, as long as [`Self::raw`]
    /// says, through `room` of [`Self::room`] bytes. `out` is written once, front to
    /// back, and never read: it may be write-combined memory, which `room` may not.
    /// A block stored as it is leaves `room` alone.
    pub fn unpack(&self, at: usize, room: &mut [u8], out: &mut [u8]) -> Result<(), Refusal> {
        let start = if at == 0 { 0 } else { self.end(at - 1) };
        let bytes = &self.data[start..self.end(at)];
        if check(bytes) != u32_at(self.table, at * RECORD + 4) {
            return Err(CACHE_ENTRY_CORRUPT);
        }
        assert_eq!(out.len(), self.raw(at).len(), "the room of a block");
        if bytes.len() == out.len() {
            out.copy_from_slice(bytes);
            return Ok(());
        }
        let room = &mut room[..out.len()];
        unpack(bytes, room)?;
        self.order.undo(room, out);
        Ok(())
    }
}

/// `raw` as the unit a store keeps: [`encode_blocks`] with blocks of [`BLOCK`], then
/// unpacked again into `back`, room to use again, and compared with `raw`.
pub fn encode_kept(raw: &[u8], order: Order, back: &mut Vec<u8>) -> Result<Vec<u8>, Refusal> {
    let unit = encode_blocks(raw, BLOCK, order)?;
    decode_blocks(&unit, raw.len(), back)?;
    if back.as_slice() == raw { Ok(unit) } else { Err(UNIT_DIFFERS) }
}

/// The whole unit `stored` into `out`, emptied first, each block checked. A unit of
/// another length than `raw_len` is damaged. For who has no thread to share it with.
pub fn decode_blocks(stored: &[u8], raw_len: usize, out: &mut Vec<u8>) -> Result<(), Refusal> {
    let unit = Blocks::of(stored)?;
    if unit.raw_len() != raw_len {
        return Err(CACHE_ENTRY_CORRUPT);
    }
    out.clear();
    out.resize(raw_len, 0);
    let mut room = vec![0; unit.room()];
    (0..unit.count()).try_for_each(|at| unit.unpack(at, &mut room, &mut out[unit.raw(at)]))
}

#[cfg(test)]
mod tests;
