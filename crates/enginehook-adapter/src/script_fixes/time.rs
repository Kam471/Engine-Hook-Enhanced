//! Constants of a script that follow the frame time.
//!
//! The interpreter has a code for each instruction and jumps through a table
//! of pointers; some codes no script uses. Three of them lead here. Two put a
//! value of [`SLOTS`] on the stack, which the title's own instruction of the
//! same length would put there as a constant. A row changes that instruction
//! and names the slot. The third reads a number of an object, as the title's
//! own does, and fits it to the frame: for constants that a script keeps in
//! an object, where no load can name them. Once a frame, before the scripts
//! run, what the scripts loaded so far read gets its value ([`super::clock`]).

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

use enginehook_contract::refusal::{Refusal, stop};
use enginehook_seam::install::{self, Names};
use enginehook_seam::sitetable::{ImageIdentity, SiteEntry, SiteTable};
use enginehook_seam::{call_site, patch_data};

use super::clock::{Clock, Fields, PARTS, Rule};

/// Seam of the scripts' clock.
pub const SEAM: &str = "policy/script-time";

const SITES: &str = include_str!("../../sites/script-time.toml");

const BAD_TABLE: Refusal = Refusal::new("script-time-site-table");
const BAD_IMAGE: Refusal = Refusal::new("script-time-image-mismatch");
const BAD_SITE: Refusal = Refusal::new("script-time-site-row");
pub(super) const BAD_BYTES: Refusal = Refusal::new("script-time-site-bytes");
/// A pointer of the interpreter's table is not the one we read there.
pub(super) const OTHER_CODES: Refusal = Refusal::new("script-time-code-table");
const HOOK_FAILED: Refusal = Refusal::new("script-time-hook-failed");
const NOT_INSTALLED: Refusal = Refusal::new("script-time-hook-without-install");
const REFUSALS: Names = Names { image: BAD_IMAGE, row: BAD_SITE, bytes: BAD_BYTES };

/// The instruction codes the interpreter's table has a pointer for.
const CODES: usize = 530;

/// A value that follows the frame time: a row names it by its number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub number: u8,
    pub rule: Rule,
    /// What the script loads at 30 frames a second.
    pub constant: f32,
}

/// The value of each slot in this frame. An operand is one byte, so a read is
/// always inside.
pub(super) static SLOTS: [AtomicU32; 256] = [const { AtomicU32::new(0) }; 256];
/// The slots of the scripts loaded so far.
static USED: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
/// [`Fields`] of this frame, as the instruction below reads it: the factor of
/// a step, and factor and rest of each part.
static STEP: AtomicU32 = AtomicU32::new(1.0f32.to_bits());
static SHARES: [[AtomicU32; 2]; PARTS] = [const { [AtomicU32::new(1.0f32.to_bits()), AtomicU32::new(0)] }; PARTS];
/// A script that reads them is loaded.
static FIELDS_USED: AtomicBool = AtomicBool::new(false);
/// Where the interpreter goes on.
pub(super) static NEXT_OF_3: AtomicUsize = AtomicUsize::new(0);
pub(super) static NEXT_OF_6: AtomicUsize = AtomicUsize::new(0);

/// An instruction of 3 bytes: puts slot `[rsp+30h]` on the stack as 64 bits.
/// The interpreter jumps here: `r13` leads to the stack's end, `rax`, `rcx`
/// and the flags are free, the rest is the interpreter's own.
#[unsafe(naked)]
pub(super) extern "system" fn load_of_3() {
    core::arch::naked_asm!(
        "movzx eax, byte ptr [rsp + 0x30]",
        "lea rcx, [rip + {slots}]",
        "mov eax, dword ptr [rcx + rax*4]",
        "mov rcx, qword ptr [r13]",
        "mov qword ptr [rcx], rax",
        "add qword ptr [r13], 8",
        "jmp qword ptr [rip + {next}]",
        slots = sym SLOTS,
        next = sym NEXT_OF_3,
    )
}

/// An instruction of 6 bytes: the same as 32 bits; the title's code it goes
/// on with moves the stack's end.
#[unsafe(naked)]
pub(super) extern "system" fn load_of_6() {
    core::arch::naked_asm!(
        "movzx eax, byte ptr [rsp + 0x30]",
        "lea rcx, [rip + {slots}]",
        "mov eax, dword ptr [rcx + rax*4]",
        "mov rcx, qword ptr [r13]",
        "mov dword ptr [rcx], eax",
        "jmp qword ptr [rip + {next}]",
        slots = sym SLOTS,
        next = sym NEXT_OF_6,
    )
}

/// In the operand of [`field_of_3`]: the number is a step, not a share. The
/// numbers lie at multiples of 4, so the title's operand has it clear.
#[cfg(test)]
pub(super) const IS_STEP: u8 = 1;

/// An instruction of 3 bytes: puts the `f32` at `[rsp+30h] + 8` of the object
/// on the stack in the object's place, as the title's own of this length, and
/// fits it to the frame. A share outside of 0 to 1 is none and stays as it is.
#[unsafe(naked)]
pub(super) extern "system" fn field_of_3() {
    core::arch::naked_asm!(
        "movzx edx, byte ptr [rsp + 0x30]",
        "mov rax, qword ptr [r13]",
        "and edx, 0xFC",
        "mov rcx, qword ptr [rax - 8]",
        "vmovss xmm0, dword ptr [rcx + rdx + 8]",
        "test byte ptr [rsp + 0x30], 1",
        "jnz 2f",
        "vmulss xmm1, xmm0, dword ptr [rip + {parts}]",
        "vcvttss2si ecx, xmm1",
        "cmp ecx, {count}",
        "jae 3f",
        "lea rdx, [rip + {shares}]",
        "vmulss xmm0, xmm0, dword ptr [rdx + rcx*8]",
        "vaddss xmm0, xmm0, dword ptr [rdx + rcx*8 + 4]",
        "jmp 3f",
        "2:",
        "vmulss xmm0, xmm0, dword ptr [rip + {step}]",
        "3:",
        "vmovss dword ptr [rax - 8], xmm0",
        "jmp qword ptr [rip + {next}]",
        parts = sym PARTS_F32,
        count = const PARTS,
        shares = sym SHARES,
        step = sym STEP,
        next = sym NEXT_OF_3,
    )
}

static PARTS_F32: f32 = PARTS as f32;

type Update = extern "system" fn(u64) -> u64;

struct Running {
    update: Update,
    /// Address of the game's step, seconds as `f32`.
    step: usize,
    slots: Vec<Slot>,
    clock: Mutex<Clock>,
}

static RUNNING: OnceLock<Running> = OnceLock::new();

/// In place of the title's one call that runs all scripts for a frame.
extern "system" fn update(flag: u64) -> u64 {
    let Some(running) = RUNNING.get() else { stop(SEAM, NOT_INSTALLED) };
    // SAFETY: a `f32` of the loaded image, by the verified row. The title's
    // timer wrote it before it raised the frame number that starts this work.
    let step = unsafe { (running.step as *const f32).read_volatile() };
    let mut clock = running.clock.lock().unwrap_or_else(PoisonError::into_inner);
    clock.add(step);
    fill(&running.slots, &clock);
    if FIELDS_USED.load(Ordering::Relaxed) {
        fit(&Fields::of(&clock));
    }
    drop(clock);
    (running.update)(flag)
}

/// The value of every slot in use.
pub(super) fn fill(slots: &[Slot], clock: &Clock) {
    for slot in slots {
        if USED[usize::from(slot.number / 64)].load(Ordering::Relaxed) >> (slot.number % 64) & 1 == 1 {
            let place = &SLOTS[usize::from(slot.number)];
            place.store(slot.rule.bits(slot.constant, place.load(Ordering::Relaxed), clock), Ordering::Relaxed);
        }
    }
}

/// What [`field_of_3`] makes of the numbers it reads from now on.
pub(super) fn fit(fields: &Fields) {
    STEP.store(fields.step.to_bits(), Ordering::Relaxed);
    for (place, (factor, rest)) in SHARES.iter().zip(fields.shares) {
        place[0].store(factor.to_bits(), Ordering::Relaxed);
        place[1].store(rest.to_bits(), Ordering::Relaxed);
    }
}

/// A script with [`field_of_3`] is loaded. Until the next frame it reads the
/// numbers as they are.
pub(super) fn fields_used() {
    FIELDS_USED.store(true, Ordering::Relaxed);
}

/// A script that reads slot `number` is loaded. Until the next frame it reads
/// its own constant.
pub(super) fn used(number: u8) {
    USED[usize::from(number / 64)].fetch_or(1 << (number % 64), Ordering::Relaxed);
}

/// What a row of the site table is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    /// The call of `target` that goes to our hook.
    Call { target: usize },
    /// Compared only: an instruction whose last 32 bits name `target`.
    Reaches { target: usize },
    /// Compared only: code; for `code`, what the table leads to.
    Code { code: Option<usize> },
}

struct Site<'a> {
    name: &'a str,
    rva: usize,
    bytes: &'a [u8],
    form: Form,
}

fn decode(entry: &SiteEntry) -> Result<Site<'_>, Refusal> {
    entry.verify().map_err(|_| BAD_SITE)?;
    let rva = entry.rva.and_then(|rva| usize::try_from(rva).ok()).ok_or(BAD_SITE)?;
    let number = |key: &str| entry.fields.get(key).and_then(|f| f.as_int()).and_then(|v| usize::try_from(v).ok());
    let target = || {
        let last = entry.bytes.last_chunk::<4>().map(|b| i32::from_le_bytes(*b) as isize)?;
        let named = rva.checked_add(entry.bytes.len())?.checked_add_signed(last)?;
        (number("target_rva") == Some(named)).then_some(named)
    };
    let form = match entry.fields.get("form").and_then(|f| f.as_str()) {
        Some("call") if entry.bytes.len() == 5 && entry.bytes[0] == 0xE8 => Form::Call { target: target().ok_or(BAD_SITE)? },
        Some("reaches") => Form::Reaches { target: target().ok_or(BAD_SITE)? },
        Some("code") => Form::Code { code: number("code") },
        _ => return Err(BAD_SITE),
    };
    Ok(Site { name: &entry.name, rva, bytes: &entry.bytes, form })
}

/// The places the rows name, as offsets of the image.
#[derive(Debug, PartialEq, Eq)]
struct Places {
    call: (usize, [u8; 5]),
    update: usize,
    table: usize,
    step: usize,
    next: [usize; 2],
    /// Code and place of the three spare instructions: a slot in 3 and in 6
    /// bytes, a number of an object in 3.
    spare: [(usize, usize); 3],
}

fn places(sites: &[Site]) -> Result<Places, Refusal> {
    let site = |name: &str| sites.iter().find(|site| site.name == name).ok_or(BAD_SITE);
    let reached = |name: &str| match site(name)?.form {
        Form::Reaches { target } => Ok(target),
        _ => Err(BAD_SITE),
    };
    let next = |name: &str| match site(name)?.form {
        Form::Code { code: None } => Ok(site(name)?.rva),
        _ => Err(BAD_SITE),
    };
    let spare = |name: &str| match site(name)?.form {
        Form::Code { code: Some(code) } if code < CODES => Ok((code, site(name)?.rva)),
        _ => Err(BAD_SITE),
    };
    let call = site("script_update")?;
    let Form::Call { target: update } = call.form else { return Err(BAD_SITE) };
    let places = Places {
        call: (call.rva, call.bytes.try_into().map_err(|_| BAD_SITE)?),
        update,
        table: reached("code_table")?,
        step: reached("frame_step")?,
        next: [next("next_of_3")?, next("next_of_6")?],
        spare: [spare("spare_of_3")?, spare("spare_of_6")?, spare("spare_for_field")?],
    };
    if sites.len() == 8 { Ok(places) } else { Err(BAD_SITE) }
}

/// A checked image, ready for the writes.
pub(super) struct Ready {
    base: usize,
    places: Places,
}

/// Compares the image loaded at `base`, whose measured identity is
/// `observed`, with every row and with the table. Writes nothing.
pub(super) fn check(base: usize, observed: &ImageIdentity) -> Result<Ready, Refusal> {
    let table = SiteTable::parse(SITES).map_err(|_| BAD_TABLE)?;
    table.verify_image(observed).map_err(|_| BAD_IMAGE)?;
    let sites = table.by_seam(SEAM).map(decode).collect::<Result<Vec<_>, _>>()?;
    let places = places(&sites)?;
    // SAFETY: a caller-supplied loaded image that holds the sites.
    unsafe { install::live(base, sites.iter().map(|site| (site.rva, site.bytes)), REFUSALS) }?;
    for (code, rva) in places.spare {
        // SAFETY: inside the table, which the verified row names.
        if unsafe { ((base + places.table) as *const usize).add(code).read() } != base + rva {
            return Err(OTHER_CODES);
        }
    }
    Ok(Ready { base, places })
}

impl Ready {
    /// Puts the clock and the three instructions in.
    pub(super) fn install(self, slots: Vec<Slot>) -> Result<(), Refusal> {
        let Ready { base, places } = self;
        for slot in &slots {
            SLOTS[usize::from(slot.number)].store(slot.rule.plain(slot.constant), Ordering::Relaxed);
        }
        NEXT_OF_3.store(base + places.next[0], Ordering::Release);
        NEXT_OF_6.store(base + places.next[1], Ordering::Release);
        // SAFETY: the function the verified call names; it takes one flag.
        let title = unsafe { std::mem::transmute::<usize, Update>(base + places.update) };
        let running = Running { update: title, step: base + places.step, slots, clock: Mutex::new(Clock::new()) };
        RUNNING.set(running).map_err(|_| HOOK_FAILED)?;
        let (rva, bytes) = &places.call;
        // SAFETY: the bytes just compared, a whole call; the title has not
        // started and the hook has the signature of what it stands for.
        unsafe { call_site(base + rva, bytes, update as *const () as usize) }.map_err(|_| HOOK_FAILED)?;
        let ours = [load_of_3 as *const () as usize, load_of_6 as *const () as usize, field_of_3 as *const () as usize];
        for ((code, rva), ours) in places.spare.into_iter().zip(ours) {
            let at = base + places.table + code * 8;
            // SAFETY: a pointer of the table, just compared; no script runs
            // before the title starts.
            unsafe { patch_data(at, &(base + rva).to_le_bytes(), &ours.to_le_bytes()) }.map_err(|_| HOOK_FAILED)?;
        }
        Ok(())
    }
}

/// Offline audit of the compiled-in sites against `image` (read-only).
pub fn audit(image: &[u8], observed: &ImageIdentity) -> crate::audit::Audit {
    let Ok(table) = SiteTable::parse(SITES) else {
        return crate::audit::Audit::refused("script-time", BAD_TABLE);
    };
    crate::audit::run(
        "script-time",
        &table,
        image,
        observed,
        &[SEAM],
        REFUSALS,
        decode,
        |site| (site.rva, site.bytes.len(), matches!(site.form, Form::Call { .. })),
        |sites| places(sites).map(drop),
    )
}
