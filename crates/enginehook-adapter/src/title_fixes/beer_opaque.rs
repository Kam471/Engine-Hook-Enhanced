//! Beer 0.15.6 raw opaque reflection controls for the matching game build.
//! Adapted from beer-hle rrtitle.rs + rtultra.rs (GPL-3.0-or-later).
//! Installed once in the private mapped image by EngineHook at startup.
//! No live instruction writes. The existing drawing marker latches the
//! preceding DLSSD success for this frame. Losing guides reverts the filters.
use super::{REFUSALS, install, restore};
use enginehook_d3d12::streamline;
use enginehook_seam::call_stub;
use std::sync::atomic::{
    AtomicI32, AtomicU8, AtomicU32, AtomicUsize,
    Ordering::{Acquire, Relaxed, Release, SeqCst},
};
const SR_SPATIAL: usize = 0x06B4_E030;
const REFL_CUT: usize = 0x06B4_E038;
const TRACE_INPUT: i32 = 0x0AB4_B8BC;
const TRACE_ONE: i32 = 0x05FC_6ED8;
static IMAGE: AtomicUsize = AtomicUsize::new(0);
static ASKED: AtomicU8 = AtomicU8::new(0);
static SSR: AtomicU8 = AtomicU8::new(0);
static SPATIAL: SpatialCells = SpatialCells::new();

unsafe fn write(base: usize, rva: usize, value: i32) {
    // The fully matched graphics row is writable and aligned.
    unsafe { ((base + rva) as *mut i32).write_volatile(value) }
}

fn select(on: bool) {
    let base = IMAGE.load(Acquire);
    if base == 0 {
        return;
    }
    // SAFETY: startup checked the image and the spatial writer. Its stub
    // and this function use the same lock, including across title resets.
    unsafe { title_decision(&SPATIAL, base, &ASKED, on) };
    SSR.store(u8::from(on), Release);
}

const HALF_GRID: &[u8] = &[1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0];
const FULL_GRID: &[u8] = &[0; 12];
const NATIVE_GRID: &[u8] = &[0xc6, 0x05, 0xdd, 0x28, 0x56, 0x05, 0x00];
const SITES: &[(usize, &[u8])] = &[
    (0x01EE_D73E, &[0x89, 0x0d, 0xec, 0x08, 0xc6, 0x04]),
    (0x0022_AF02, &[0x80, 0x3d, 0x2f, 0x31, 0x92, 0x06, 0]),
    (
        0x0359_2869,
        &[
            0xc5, 0xfa, 0x10, 0x05, 0x4b, 0x90, 0x5b, 0x07, 0xc5, 0xf8, 0x2e, 0x05, 0x5f, 0x46,
            0xa3, 0x02, 0x0f, 0x93, 0xc0,
        ],
    ),
    (0x0022_AF09, &[0x0f, 0x84, 0x03, 0x01, 0, 0]),
    (0x01EE_D726, &[0x8b, 0x8d, 0x38, 0x01, 0, 0]),
    (0x015E_B674, &[0x0f, 0x97, 0x05, 0xdd, 0x28, 0x56, 0x05]),
    (0x06B4_D780, HALF_GRID),
    (0x06B4_D880, HALF_GRID),
    (0x06B4_D980, HALF_GRID),
];

fn stubs(base: usize) -> [Vec<u8>; 3] {
    let asked = ASKED.as_ptr() as usize;
    [
        spatial_stub(base, &SPATIAL, asked),
        cut_stub(base + REFL_CUT, asked),
        trace_stub(base, TRACE_INPUT, TRACE_ONE, SSR.as_ptr() as usize),
    ]
}
pub(super) fn place(base: usize) {
    if !streamline::raw_wanted() || IMAGE.load(Acquire) != 0 {
        return;
    }
    // SAFETY: invoked only after the normal title-fixes identity comparison
    // and before execution. Do not touch even one site on a mismatch.
    if unsafe { install::live(base, SITES.iter().copied(), REFUSALS) }.is_err() {
        tracing::warn!("Beer raw: title signature mismatch, normal filters retained");
        return;
    }
    // SAFETY: the spatial store above targets this exact i32 cell.
    SPATIAL.fresh.store(
        unsafe { ((base + SR_SPATIAL) as *const i32).read_volatile() },
        Relaxed,
    );
    let code = stubs(base);
    for (index, stub) in code.iter().enumerate() {
        let (rva, bytes) = SITES[index];
        // SAFETY: whole checked title graphics instructions, startup only.
        if let Err(why) = unsafe { call_stub(base + rva, bytes, stub) } {
            for &(at, old) in SITES[..index].iter().rev() {
                unsafe { restore(base + at, old) };
            }
            tracing::warn!(
                ?why,
                "Beer raw: could not install title control, filters retained"
            );
            return;
        }
    }
    // Beer rrtitle.rs REF_SITES 1,4,5,6. Like Beer, keep a full grid
    // even on individual fallback frames so surfaces never change size.
    for i in 5..SITES.len() {
        let (at, old) = SITES[i];
        // SAFETY: exact preflight before title execution. Only the first row
        // is an instruction, the other three are the title's quality data.
        let r = unsafe {
            if i == 5 {
                enginehook_seam::patch(base + at, old, NATIVE_GRID)
            } else {
                enginehook_seam::patch_data(base + at, old, FULL_GRID)
            }
        };
        if let Err(why) = r {
            for j in (5..i).rev() {
                let (dst, was) = SITES[j];
                unsafe {
                    if j == 5 {
                        restore(base + dst, was)
                    } else {
                        let _ = enginehook_seam::patch_data(base + dst, FULL_GRID, was);
                    }
                }
            }
            for &(at, old) in SITES[..3].iter().rev() {
                unsafe { restore(base + at, old) }
            }
            tracing::warn!(?why, "Beer raw: full grid unavailable, keeping normal path");
            return;
        }
    }
    tracing::info!("Beer raw: full reflection grid selected for this session");
    IMAGE.store(base, Release);
    if streamline::set_raw_switch(select) {
        tracing::info!("Beer raw: opaque filters armed, waiting for 8 clean RR frames");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_raw_filter_on_start_or_loss_of_rr() {
        let cells = SpatialCells::new();
        let flag = AtomicU8::new(0);
        let mut spatial = 7i32;
        let base = std::ptr::addr_of_mut!(spatial) as usize - SR_SPATIAL;
        cells.fresh.store(7, Relaxed);
        for (on, v) in [(false, 7), (true, 0), (true, 0), (false, 7)] {
            unsafe { title_decision(&cells, base, &flag, on) };
            assert_eq!(spatial, v);
            assert_eq!(flag.load(Acquire), u8::from(on));
        }
    }
    #[test]
    fn raw_sites_fit_the_engine_loader() {
        for stub in stubs(0x140000000) {
            assert!(stub.len() <= 128);
            assert_eq!(stub.last(), Some(&0xc3));
        }
        assert!(SITES[..3].iter().all(|(_, s)| (5..=19).contains(&s.len())));
    }
}
pub(crate) fn trace_stub(base: usize, input_rva: i32, one_rva: i32, flag: usize) -> Vec<u8> {
    let mut code = vec![0x48, 0xb9];
    code.extend((base as u64).to_le_bytes());
    code.extend([0xc5, 0xfa, 0x10, 0x81]);
    code.extend(input_rva.to_le_bytes());
    code.extend([0xc5, 0xf8, 0x2e, 0x81]);
    code.extend(one_rva.to_le_bytes());
    code.extend([0x0f, 0x93, 0xc0, 0x48, 0xb9]);
    code.extend((flag as u64).to_le_bytes());
    code.extend([0x8a, 0x09, 0xf6, 0xd1, 0x20, 0xc8, 0xc3]);
    code
}

pub(crate) fn cut_stub(cut: usize, asked: usize) -> Vec<u8> {
    let mut code = vec![0x50, 0x48, 0xb8];
    code.extend((asked as u64).to_le_bytes());
    code.extend([0x80, 0x38, 0x00, 0x75, 0x0f, 0x48, 0xb8]);
    code.extend((cut as u64).to_le_bytes());
    code.extend([0x80, 0x38, 0x00, 0x58, 0xc3, 0x58, 0x48, 0x85, 0xe4, 0xc3]);
    code
}
#[repr(C)]
pub(crate) struct SpatialCells {
    pub(crate) lock: AtomicU8,
    pub(crate) fresh: AtomicI32,
    pub(crate) resets: AtomicU32,
    #[cfg(test)]
    pub(crate) taken: AtomicU32,
}

impl SpatialCells {
    pub(crate) const fn new() -> Self {
        SpatialCells {
            lock: AtomicU8::new(0),
            fresh: AtomicI32::new(0),
            resets: AtomicU32::new(0),
            #[cfg(test)]
            taken: AtomicU32::new(0),
        }
    }

    fn locked<R>(&self, f: impl FnOnce() -> R) -> R {
        #[cfg(test)]
        self.taken.fetch_add(1, Relaxed);
        while self.lock.swap(1, Acquire) != 0 {
            std::hint::spin_loop();
        }
        let r = f();
        self.lock.store(0, Release);
        r
    }
}
pub(crate) unsafe fn title_decision(
    cells: &SpatialCells,
    base: usize,
    flag: &AtomicU8,
    asked: bool,
) {
    cells.locked(|| {
        let was_asked = flag.swap(u8::from(asked), SeqCst) != 0;
        if asked || was_asked {
            unsafe {
                write(
                    base,
                    SR_SPATIAL,
                    if asked { 0 } else { cells.fresh.load(Relaxed) },
                )
            };
        }
    })
}
pub(crate) fn spatial_stub(base: usize, cells: &SpatialCells, asked: usize) -> Vec<u8> {
    let imm = |code: &mut Vec<u8>, op: [u8; 2], v: usize| {
        code.extend(op);
        code.extend((v as u64).to_le_bytes());
    };
    let mut code = vec![0x9c, 0x50, 0x52];
    imm(&mut code, [0x48, 0xba], cells.lock.as_ptr() as usize);
    code.extend([
        0xb0, 0x01, 0x86, 0x02, 0x84, 0xc0, 0x74, 0x04, 0xf3, 0x90, 0xeb, 0xf4,
    ]);
    imm(&mut code, [0x48, 0xb8], cells.fresh.as_ptr() as usize);
    code.extend([0x89, 0x08]);
    imm(&mut code, [0x48, 0xb8], cells.resets.as_ptr() as usize);
    code.extend([0xff, 0x00]);
    imm(&mut code, [0x48, 0xb8], asked);
    code.extend([0x80, 0x38, 0x00]);
    imm(&mut code, [0x48, 0xb8], base + SR_SPATIAL);
    code.extend([
        0x75, 0x09, 0x89, 0x08, 0xc6, 0x02, 0x00, 0x5a, 0x58, 0x9d, 0xc3,
    ]);
    code.extend([
        0xc7, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc6, 0x02, 0x00, 0x5a, 0x58, 0x9d, 0x31, 0xc9, 0xc3,
    ]);
    code
}
