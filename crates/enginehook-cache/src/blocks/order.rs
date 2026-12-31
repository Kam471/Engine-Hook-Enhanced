//! The orders the bytes of a block may be put in before they are packed, so that
//! equal ones lie together.
//!
//! One form, with two sets of numbers: the bytes are records of [`P`](undo) fields
//! of `E` bytes, and every field goes into a lane of its own, the first lane first.
//! Bytes past the last whole record stay as they are behind the lanes, so every
//! length has its order and comes back.

/// The order of a unit's bytes; the number is the one in its header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Order {
    /// As they are.
    #[default]
    Plain = 0,
    /// Records of 16 bytes, a lane for each byte: what vertices and other tables
    /// of numbers gain from.
    Bytes16 = 1,
    /// Records of 8 bytes, a lane for each half: the end colours of every BC1
    /// block, then their indices.
    Halves8 = 2,
}

impl Order {
    /// The order of that number in a header.
    pub(super) fn of(number: u8) -> Option<Self> {
        [Self::Plain, Self::Bytes16, Self::Halves8].into_iter().find(|order| *order as u8 == number)
    }

    /// `raw` in this order.
    pub(super) fn apply(self, raw: &[u8]) -> Vec<u8> {
        match self {
            Self::Plain => raw.to_vec(),
            Self::Bytes16 => apply::<16, 1>(raw),
            Self::Halves8 => apply::<2, 4>(raw),
        }
    }

    /// The bytes that [`Self::apply`] made `lanes` of, into `out`, which is as long.
    /// `out` is written once, front to back, and never read: it may be
    /// write-combined memory.
    pub(super) fn undo(self, lanes: &[u8], out: &mut [u8]) {
        match self {
            Self::Plain => out.copy_from_slice(lanes),
            Self::Bytes16 => undo::<16, 1>(lanes, out),
            Self::Halves8 => undo::<2, 4>(lanes, out),
        }
    }
}

fn apply<const P: usize, const E: usize>(raw: &[u8]) -> Vec<u8> {
    let (records, rest) = raw.split_at(raw.len() / (P * E) * (P * E));
    let mut out = Vec::with_capacity(raw.len());
    for field in 0..P {
        for record in records.chunks_exact(P * E) {
            out.extend_from_slice(&record[field * E..][..E]);
        }
    }
    out.extend_from_slice(rest);
    out
}

fn undo<const P: usize, const E: usize>(lanes: &[u8], out: &mut [u8]) {
    assert_eq!(lanes.len(), out.len());
    let count = lanes.len() / (P * E);
    let (lanes, rest) = lanes.split_at(count * P * E);
    let (records, end) = out.split_at_mut(lanes.len());
    #[cfg(target_feature = "avx2")]
    let from = wide::undo::<P, E>(lanes, records);
    #[cfg(not(target_feature = "avx2"))]
    let from = 0;
    for (at, record) in records.chunks_exact_mut(P * E).enumerate().skip(from) {
        for (field, bytes) in record.chunks_exact_mut(E).enumerate() {
            bytes.copy_from_slice(&lanes[(field * count + at) * E..][..E]);
        }
    }
    end.copy_from_slice(rest);
}

/// The product's processors all have AVX2 (`.cargo/config.toml`). The slower
/// order is undone at 23 GB/s (a copy: 49), so a wider form could save about 0.02 ms
/// for each MiB and is not worth its code.
#[cfg(target_feature = "avx2")]
mod wide {
    use std::arch::x86_64::*;

    /// Undoes whole groups of 32 / `E` records; how many records it did.
    pub(super) fn undo<const P: usize, const E: usize>(lanes: &[u8], records: &mut [u8]) -> usize {
        const { assert!(P.is_power_of_two() && P >= 2 && P <= 16 && (E == 1 || E == 4)) };
        let (count, group) = (records.len() / (P * E), 32 / E);
        assert_eq!(lanes.len(), count * P * E);
        let mut done = 0;
        while done + group <= count {
            // SAFETY: AVX2 is there (the module's condition). Lane `i` is the bytes
            // from `i * count * E`, `count * E` long, of which 32 from `done * E` are
            // read; `P` times 32 bytes are written from record `done`, and `group`
            // records are as many.
            unsafe {
                let mut v = [_mm256_setzero_si256(); P];
                for (i, v) in v.iter_mut().enumerate() {
                    *v = _mm256_loadu_si256(lanes.as_ptr().add((i * count + done) * E).cast());
                }
                // Each round interleaves the lanes with those half of them away;
                // after the last one each half of a register holds whole
                // records, their fields in order.
                let mut round = P;
                while round > 1 {
                    let from = v;
                    for i in 0..P / 2 {
                        let (a, b) = (from[i], from[i + P / 2]);
                        (v[2 * i], v[2 * i + 1]) = match E {
                            1 => (_mm256_unpacklo_epi8(a, b), _mm256_unpackhi_epi8(a, b)),
                            _ => (_mm256_unpacklo_epi32(a, b), _mm256_unpackhi_epi32(a, b)),
                        };
                    }
                    round /= 2;
                }
                // The lower halves are the group's first records, the upper its last.
                let out = records.as_mut_ptr().add(done * P * E).cast::<__m256i>();
                for i in 0..P / 2 {
                    _mm256_storeu_si256(out.add(i), _mm256_permute2x128_si256::<0x20>(v[2 * i], v[2 * i + 1]));
                }
                for i in 0..P / 2 {
                    _mm256_storeu_si256(out.add(P / 2 + i), _mm256_permute2x128_si256::<0x31>(v[2 * i], v[2 * i + 1]));
                }
            }
            done += group;
        }
        done
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every length around the records and the groups comes back, and the bytes are
    /// where the header's number says.
    #[test]
    fn every_length_comes_back() {
        let raw: Vec<u8> = (0..2000usize).map(|i| (i * 7 ^ i >> 5) as u8).collect();
        for order in [Order::Plain, Order::Bytes16, Order::Halves8] {
            for len in (0..1100).chain([1536, 1999]) {
                let lanes = order.apply(&raw[..len]);
                let mut out = vec![0xAA; len];
                order.undo(&lanes, &mut out);
                assert!(out == raw[..len], "{order:?} {len}");
            }
            assert_eq!(Order::of(order as u8), Some(order));
        }
        assert_eq!(Order::of(3), None);
        let some: Vec<u8> = (0..35).collect();
        assert_eq!(Order::Bytes16.apply(&some)[..6], [0, 16, 1, 17, 2, 18]);
        assert_eq!(Order::Bytes16.apply(&some)[32..], [32, 33, 34]);
        assert_eq!(Order::Halves8.apply(&some)[..20], [0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27, 4, 5, 6, 7]);
    }
}
