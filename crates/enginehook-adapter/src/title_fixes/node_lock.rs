//! The step of an animation node that has begun also ends (`fix_node_lock`).
//!
//! An update of an animation goes from node to node. The step of a node has a
//! beginning, which takes the node's lock, and an end, which gives it back;
//! what is below the node runs between the two, and may make the step wait and
//! be taken up again. The title asks "leave this node out?" Before the
//! beginning and again before the end. When physics takes the body in between,
//! the end is left out too and the lock stays taken: the next update that does
//! not leave the node out waits for it for ever.
//!
//! Ours asks once, before the beginning. The two halves no longer ask (two
//! patches), and the driver asks the title only when no step of the node is
//! open.

/// The stub in place of the driver's call of the question: `rsi` the task,
/// whose byte +60h has a bit for each kind of step, 1 at rest; `r15b` the kind,
/// not 0 for bit 0. An open step gets "no"; else the title's `question` runs
/// with its own two arguments, in `rcx` and `rdx`.
pub(super) fn stub(question: usize) -> Vec<u8> {
    let mut code = vec![
        0x8A, 0x46, 0x60, // mov al, [rsi+60h]
        0x45, 0x84, 0xFF, // test r15b, r15b
        0x75, 0x02, // jne +2
        0xD0, 0xE8, // shr al, 1
        0xA8, 0x01, // test al, 1
        0x75, 0x03, // jne +3
        0x31, 0xC0, 0xC3, // xor eax, eax; ret
        0xFF, 0x25, 1, 0, 0, 0, // jmp [24]
        0xCC,
    ];
    code.extend_from_slice(&(question as u64).to_le_bytes());
    code
}
