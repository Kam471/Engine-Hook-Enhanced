//! LZ4 of the stored content: the pieces the CPU reads, and the blocks of a unit for the card
//! ([`crate::blocks`], which names a level of its own). The reference C decoder
//! (`LZ4_decompress_safe`) in play. Measured
//! on `levels.rpf` class-A pieces:
//! the C decoder 0.13-0.17 ms per MB, HC9 0.43-0.61 of the raw size. Level 4
//! against 9 on a sample of geometry: 107 against 76 MB/s a thread, 0.598
//! against 0.594 of the raw size, the same decode time.

use std::ffi::c_char;

use enginehook_contract::refusal::Refusal;

/// The level of the pieces the CPU reads. The compressor is nearly all of the conversion's
/// time, and a higher level saves under 1 % of the bytes. The level is not part
/// of an entry's key: blocks written at another level stay valid.
pub const LEVEL: i32 = 4;

/// The block does not decode to exactly its destination.
pub const DECODE_FAILED: Refusal = Refusal::new("stored-piece-lz4-decode");
/// A piece too large for one LZ4 block (2 GiB).
pub const TOO_LARGE: Refusal = Refusal::new("stored-piece-lz4-size");

/// `raw` as one LZ4-HC block, at [`LEVEL`].
pub fn encode(raw: &[u8]) -> Result<Vec<u8>, Refusal> {
    encode_at(raw, LEVEL)
}

/// `raw` as one LZ4-HC block, at `level`.
pub fn encode_at(raw: &[u8], level: i32) -> Result<Vec<u8>, Refusal> {
    // SAFETY: `block` hands lengths that its buffers have.
    block(raw, |from, to, len, bound| unsafe { lz4_sys::LZ4_compress_HC(from, to, len, bound, level) })
}

/// `raw` as one LZ4 block of the fast compressor, for a size to compare by.
pub fn encode_fast(raw: &[u8]) -> Result<Vec<u8>, Refusal> {
    // SAFETY: as in `encode_at`.
    block(raw, |from, to, len, bound| unsafe { lz4_sys::LZ4_compress_default(from, to, len, bound) })
}

/// `raw` through `pack`, which is given the source, the output, and the length of
/// each, and answers the bytes written.
fn block(raw: &[u8], pack: impl FnOnce(*const c_char, *mut c_char, i32, i32) -> i32) -> Result<Vec<u8>, Refusal> {
    let len = i32::try_from(raw.len()).map_err(|_| TOO_LARGE)?;
    // SAFETY: a pure function of its argument.
    let bound = unsafe { lz4_sys::LZ4_compressBound(len) };
    if bound <= 0 {
        return Err(TOO_LARGE);
    }
    let mut out = enginehook_telemetry::zeroed!(LZ4_OUT, bound, vec![0u8; bound as usize]);
    let n = pack(raw.as_ptr().cast(), out.as_mut_ptr().cast(), len, bound);
    if n <= 0 {
        return Err(TOO_LARGE);
    }
    out.truncate(n as usize);
    Ok(out)
}

/// Decodes the block `source` into `out`, which it must fill exactly.
pub fn decode_exact(source: &[u8], out: &mut [u8]) -> Result<(), Refusal> {
    let (Ok(n), Ok(cap)) = (i32::try_from(source.len()), i32::try_from(out.len())) else { return Err(DECODE_FAILED) };
    // SAFETY: `LZ4_decompress_safe` reads at most `n` and writes at most
    // `cap` bytes; it returns a negative count for a malformed block.
    let got = unsafe { lz4_sys::LZ4_decompress_safe(source.as_ptr().cast(), out.as_mut_ptr().cast(), n, cap) };
    if got != cap { Err(DECODE_FAILED) } else { Ok(()) }
}
