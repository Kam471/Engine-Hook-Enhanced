//! What the player's vehicle does, read after each of the title's script
//! updates, for the motors in an Xbox pad's triggers
//! (`enginehook_pads::impulse`).
//!
//! Six of the title's own script functions answer: who the player is, the
//! vehicle, its speed, whether it is in the air and how whole its engine is.
//! They are called where the title calls them, on the thread that just ran its
//! scripts. The wheels are read from memory beside them ([`wheels`]).
//!
//! From Tequila v1.0.0 (`tequila-pc/src/{scripthook,impulse}.rs`, through Darner,
//! GPL-3.0-or-later). Build 1.0.2.1 alone: each function's guard names its hash,
//! and with one that is not where it should be nothing is hooked.

mod vehicle;
mod wheels;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use enginehook_pads::impulse::{self, Sample};

/// The script update (`rcx`: the collection of threads) and how it begins:
/// `push r15; push r14; push rsi; push rdi; push rbp; push rbx; sub rsp, 28h`.
const UPDATE: usize = 0x4f6_77a0;
const UPDATE_PROLOGUE: [u8; 12] = [0x41, 0x57, 0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xec, 0x28];

/// A script function: where it is and the hash it is known by.
#[derive(Clone, Copy)]
struct Native {
    rva: usize,
    hash: u64,
}

const PLAYER_PED_ID: Native = Native { rva: 0x450_4480, hash: 0x6471_f11f_f69d_8a77 };
const GET_VEHICLE_PED_IS_IN: Native = Native { rva: 0x4bf_5050, hash: 0xe5d1_5782_9f6b_52fe };
const GET_ENTITY_SPEED: Native = Native { rva: 0x3c0_a900, hash: 0x5acc_207e_0494_5aef };
const GET_ENTITY_SPEED_VECTOR: Native = Native { rva: 0x3c0_a880, hash: 0x95be_623a_0d24_f67e };
const IS_ENTITY_IN_AIR: Native = Native { rva: 0x3c0_ded0, hash: 0xb68d_ff49_7791_c813 };
const GET_VEHICLE_ENGINE_HEALTH: Native = Native { rva: 0x4a8_65d0, hash: 0xbc4d_df7e_6f24_0053 };
const NATIVES: [Native; 6] =
    [PLAYER_PED_ID, GET_VEHICLE_PED_IS_IN, GET_ENTITY_SPEED, GET_ENTITY_SPEED_VECTOR, IS_ENTITY_IN_AIR, GET_VEHICLE_ENGINE_HEALTH];

static BASE: AtomicUsize = AtomicUsize::new(0);
static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static WHEELS: Mutex<wheels::Detector> = Mutex::new(wheels::Detector::NEW);

/// The hash a script function's argument guard names: `cmp dword [rcx+10h], 0`
/// and a `js`, whose target loads it with `mov r64, imm64`. `read` gives bytes of
/// the image by their place in it.
fn hash_of<'a>(read: impl Fn(usize, usize) -> Option<&'a [u8]>, at: usize) -> Option<u64> {
    let code = read(at, 64)?;
    let guard = code.windows(4).position(|b| b == [0x83, 0x79, 0x10, 0x00])?;
    let target = (guard + 4..guard + 16).find_map(|j| match *code.get(j..j + 6)? {
        [0x78, short, ..] => Some((at + j + 2).wrapping_add_signed(isize::from(short as i8))),
        [0x0f, 0x88, a, b, c, d] => Some((at + j + 6).wrapping_add_signed(i32::from_le_bytes([a, b, c, d]) as isize)),
        _ => None,
    })?;
    let branch = read(target, 26)?;
    (0..16)
        .find(|&j| branch[j] == 0x48 && (0xb8..=0xbf).contains(&branch[j + 1]))
        .and_then(|j| branch[j + 2..j + 10].try_into().ok())
        .map(u64::from_le_bytes)
        .filter(|&hash| hash != 0)
}

/// What script functions take: where their arguments and their answer are, and
/// the number of arguments (`+10h`, the one the guard looks at).
#[repr(C, align(16))]
struct Context {
    args_at: *mut u64,
    ret_at: *mut u64,
    count: i32,
    reserved: u32,
    _pad: u64,
    args: [u64; 32],
    ret: [u64; 4],
}

const _: () = {
    assert!(std::mem::offset_of!(Context, count) == 0x10);
    assert!(std::mem::offset_of!(Context, args) == 0x20);
    assert!(std::mem::offset_of!(Context, ret) == 0x120);
};

/// # Safety
/// On the title's script thread after its update, with `native` checked.
unsafe fn call(base: usize, native: Native, args: &[u64]) -> [u64; 4] {
    let mut context = Context {
        args_at: std::ptr::null_mut(),
        ret_at: std::ptr::null_mut(),
        count: args.len() as i32,
        reserved: 0,
        _pad: 0,
        args: [0; 32],
        ret: [0; 4],
    };
    context.args[..args.len()].copy_from_slice(args);
    let at = &raw mut context;
    // SAFETY: `at` is the live context; the function is one the guard's hash named.
    unsafe {
        (*at).args_at = (&raw mut (*at).args).cast();
        (*at).ret_at = (&raw mut (*at).ret).cast();
        let handler: extern "system" fn(*mut Context) = std::mem::transmute(base + native.rva);
        handler(at);
        (*at).ret
    }
}

fn low(word: u64) -> f32 {
    f32::from_bits(word as u32)
}

/// The vehicle now; on foot the empty sample.
///
/// # Safety
/// As [`call`]'s.
unsafe fn vehicle_now(base: usize, now_ms: u64) -> Sample {
    let none = Sample { now_ms, ..Sample::default() };
    // SAFETY: the caller's. A handle of the title's is two words.
    unsafe {
        let [a, b, ..] = call(base, PLAYER_PED_ID, &[]);
        if (a, b) == (0, 0) {
            return none;
        }
        let [a, b, ..] = call(base, GET_VEHICLE_PED_IS_IN, &[a, b, 0]);
        if (a, b) == (0, 0) {
            return none;
        }
        let health = low(call(base, GET_VEHICLE_ENGINE_HEALTH, &[a, b])[0]);
        let local = call(base, GET_ENTITY_SPEED_VECTOR, &[a, b, 1]);
        let (throttle, brake) = impulse::pedals();
        Sample {
            valid: true,
            airborne: call(base, IS_ENTITY_IN_AIR, &[a, b])[0] & 0xff != 0,
            speed: low(call(base, GET_ENTITY_SPEED, &[a, b])[0]),
            local: [low(local[0]), low(local[0] >> 32), low(local[1])],
            // The title counts to 1000; 1 or below is taken as 0 to 1.
            engine_health: if health > 1.0 { health / 1000.0 } else { health },
            throttle,
            brake,
            now_ms,
            slip: WHEELS.lock().unwrap_or_else(PoisonError::into_inner).read(base, throttle, brake, now_ms),
        }
    }
}

type Update = extern "system" fn(usize, usize, usize, usize) -> usize;

/// In place of the script update: the update itself, then, when a pad would
/// feel it, one reading. Off a pad's sight it costs one atomic load.
extern "system" fn update(threads: usize, b: usize, c: usize, d: usize) -> usize {
    // SAFETY: the title's own function, published before the entry was written.
    let original: Update = unsafe { std::mem::transmute(ORIGINAL.load(Ordering::Acquire)) };
    let answer = original(threads, b, c, d);
    if let Some(now) = impulse::due() {
        // SAFETY: on the thread that just ran the scripts; the functions were
        // checked before the hook.
        impulse::told(&unsafe { vehicle_now(BASE.load(Ordering::Acquire), now) });
    }
    answer
}

/// # Safety
/// The title is mapped at `base` and nothing of it runs yet.
pub unsafe fn install(base: usize) {
    if !impulse::enabled() {
        tracing::info!("impulse triggers: off");
        return;
    }
    // SAFETY: a mapped image keeps its headers: `e_lfanew` at 3Ch, and the
    // optional header's `SizeOfImage` 50h behind the NT headers.
    let size = unsafe {
        let nt = base + ((base + 0x3c) as *const u32).read_unaligned() as usize;
        ((nt + 0x50) as *const u32).read_unaligned() as usize
    };
    let read = |at: usize, len: usize| {
        // SAFETY: inside the mapped image.
        (at.checked_add(len)? <= size).then(|| unsafe { std::slice::from_raw_parts((base + at) as *const u8, len) })
    };
    if let Some(other) = NATIVES.iter().find(|native| hash_of(read, native.rva) != Some(native.hash)) {
        tracing::warn!(rva = format_args!("{:#x}", other.rva), "impulse triggers: a script function is not where build 1.0.2.1 has it; left off");
        return;
    }
    BASE.store(base, Ordering::Release);
    // SAFETY: whole instructions without an address of their own, compared
    // first; the hook lives for the process.
    match unsafe { enginehook_seam::detour(base + UPDATE, &UPDATE_PROLOGUE, &[], update as *const () as usize, &ORIGINAL) } {
        Ok(()) => tracing::info!("impulse triggers: the vehicle is read after each script update, for a pad with trigger motors"),
        Err(error) => tracing::warn!(%error, "impulse triggers: the script update could not be hooked; left off"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guard_names_the_functions_hash() {
        // cmp dword [rcx+10h], 0; js +2; ret; ret; mov rax, imm64
        let mut code = vec![0x90, 0x83, 0x79, 0x10, 0x00, 0x78, 0x02, 0xc3, 0xc3, 0x48, 0xb8];
        code.extend(0x1122_3344_5566_7788u64.to_le_bytes());
        code.resize(128, 0xcc);
        let read = |at: usize, len: usize| code.get(at..at + len);
        assert_eq!(hash_of(read, 0), Some(0x1122_3344_5566_7788));
        // The same with a long jump.
        let mut long = vec![0x83, 0x79, 0x10, 0x00, 0x0f, 0x88, 0x20, 0, 0, 0];
        long.resize(0x2a, 0x90);
        long.extend([0x48, 0xb9]);
        long.extend(7u64.to_le_bytes());
        long.resize(128, 0xcc);
        assert_eq!(hash_of(|at, len| long.get(at..at + len), 0), Some(7));
        let none = [0xc3u8; 128];
        assert_eq!(hash_of(|at, len| none.get(at..at + len), 0), None);
        assert_eq!(hash_of(read, 100), None, "past the end");
    }
}
