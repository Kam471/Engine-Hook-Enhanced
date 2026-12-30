//! Minimal shared helpers so Tequila `v1.0.0` retail-exe patches
//! (`tree_change.rs`, `tree_quality.rs`, `model_detail.rs`) compile cleanly
//! inside `enginehook-adapter` with minimal diff from upstream.

pub const BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

pub mod image {
    pub const BUILD: &str = super::BUILD;

    #[inline]
    pub fn matches(base: usize, rva: usize, expected: &[u8]) -> bool {
        // SAFETY: callers validate mapped retail image bounds prior to matching.
        unsafe { std::slice::from_raw_parts((base + rva) as *const u8, expected.len()) == expected }
    }

    #[inline]
    pub fn read(addr: usize, out: &mut [u8]) -> bool {
        if addr == 0 {
            return false;
        }
        // SAFETY: callers pass verified mapped instruction/slot addresses.
        unsafe {
            std::ptr::copy_nonoverlapping(addr as *const u8, out.as_mut_ptr(), out.len());
        }
        true
    }
}

pub struct SavedPatch {
    pub addr: usize,
    pub orig: Vec<u8>,
}

impl SavedPatch {
    /// # Safety
    /// `self.addr` must point to the mapped, idle retail image region matching `self.orig.len()`.
    pub unsafe fn restore(&self) -> Result<(), String> {
        let mut current = vec![0u8; self.orig.len()];
        // SAFETY: caller guarantees mapped retail image.
        unsafe {
            std::ptr::copy_nonoverlapping(self.addr as *const u8, current.as_mut_ptr(), current.len());
            enginehook_seam::patch(self.addr, &current, &self.orig).map_err(|e| e.to_string())
        }
    }
}

/// Read `ENGINEHOOK_<suffix>`, falling back to `LARP_<suffix>` for compatibility.
pub fn env_var(suffix: &str) -> Option<String> {
    std::env::var(format!("ENGINEHOOK_{suffix}"))
        .ok()
        .or_else(|| std::env::var(format!("LARP_{suffix}")).ok())
}

pub fn enabled(suffix: &str) -> bool {
    !env_var(suffix).is_some_and(|v| {
        matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "0" | "off" | "false" | "no" | "stock" | "game"
        )
    })
}
