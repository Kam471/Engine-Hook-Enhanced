use super::{translator, LIMIT};
use enginehook_decompiler::read::container;

#[path = "../../../enginehook-decompiler/tests/common/empty.rs"]
mod empty;

/// Synthetic input for the complete reader -> tuning -> writer path.
/// Write the logical Y group number to word (Y | 65536) of a buffer
/// with an eight-byte stride. No title program or game data is used.
pub(crate) fn overlapping_y_program() -> std::sync::Arc<[u8]> {
    let mut blob = empty::empty_compute([0x3b; 16]);
    let record = blob.len() - 4 - 0x200;
    let program: [u32; 7] = [
        0x8805_ff04, 0x0001_0000, // s_or_b32 s5, s4, 65536
        0x8f06_8205,              // s_lshl_b32 s6, s5, 2
        0x7e02_0204,              // v_mov_b32 v1, s4
        0xe070_0000, 0x0600_0100, // buffer_store_dword v1, s[0:3], s6
        0xbf81_0000,              // s_endpgm
    ];
    blob.truncate(record + 0x200);
    blob.extend(program.into_iter().flat_map(u32::to_le_bytes));
    let len = blob.len() as u32;
    let mut word = |offset: usize, x: u32| blob[offset..offset + 4].copy_from_slice(&x.to_le_bytes());
    word(40, len - 44);
    word(88, len - 92);
    word(record + 0x108, (program.len() * 4) as u32);
    word(record + 0x128, 0x1a0);
    word(record + 0x130, 0x1c0);
    word(record + 0x138, 1);
    word(record + 0x13c, 1);
    word(record + 0x150, 2);
    word(record + 0x154 + 0x24, (4 << 1) | (1 << 8)); // four user words, Y in s4
    for (i, x) in [1, 0, 4, 0, 0].into_iter().enumerate() {
        word(record + 0x1a0 + 4 * i, x);
    }
    for (i, x) in [0x103, 0, 0, 8, 4].into_iter().enumerate() {
        word(record + 0x1c0 + 4 * i, x);
    }
    let native = container::native(&blob).unwrap();
    assert_eq!(native.system_registers().0[1], Some(4));
    let p = enginehook_decompiler::read::clean(&native).unwrap();
    assert!(matches!(p.resources[0].shape, enginehook_decompiler::clean::Shape::Structured { stride: 8 }));
    translator::compute_at_y(&blob, LIMIT).unwrap().dxil
}
