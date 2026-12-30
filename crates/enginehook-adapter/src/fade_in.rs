//! Let the engine fade in near geometry and props streamed into view.
//! Ported from Tequila `v1.0.0` (`native/crates/tequila-pc/src/engine/fade_in.rs`,
//! adapted from LarpSandwich Native by MochaMishu, GPL-3.0-or-later).
//!
//! `+0x2628250` starts newly loaded objects at zero opacity if their level's bit is
//! set. The title clears that mask every frame. Keep intermediate levels 1–4 out
//! of it or the coarse roads and walls can remain over their replacements.

const NEAR: u8 = 1 << 0;
const PROPS: u8 = 1 << 5;

// mov dword ptr [rip + 0x5fa01b1], 0  (title+0x9df7330)
const MASK: (usize, [u8; 10], [u8; 10]) = (
    0x3E5_7175,
    [0xC7, 0x05, 0xB1, 0x01, 0xFA, 0x05, 0, 0, 0, 0],
    [0xC7, 0x05, 0xB1, 0x01, 0xFA, 0x05, NEAR | PROPS, 0, 0, 0],
);
// add ecx, 51 -> add ecx, 17. The engine still owns the far model and camera cuts.
const STEP: (usize, [u8; 3], [u8; 3]) = (0x262_865B, [0x83, 0xC1, 0x33], [0x83, 0xC1, 0x11]);

fn wanted(value: Option<&str>) -> bool {
    !value.is_some_and(|v| {
        matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "0" | "off" | "false" | "no" | "engine" | "game" | "stock" | ""
        )
    })
}

/// # Safety
/// `base` must be the mapped retail 1.0.2.1 image, idle before title code runs.
pub unsafe fn install(base: usize) -> bool {
    if !wanted(super::tequila_compat::env_var("FADE_IN").as_deref()) {
        tracing::info!("fade_in: left at stock (ENGINEHOOK_FADE_IN)");
        return false;
    }
    // SAFETY: caller guarantees mapped retail image.
    let step_ok = unsafe {
        std::slice::from_raw_parts((base + STEP.0) as *const u8, STEP.1.len()) == STEP.1
    };
    // SAFETY: caller guarantees mapped retail image.
    let mask_ok = unsafe {
        std::slice::from_raw_parts((base + MASK.0) as *const u8, MASK.1.len()) == MASK.1
    };
    if !step_ok || !mask_ok {
        tracing::warn!("fade_in: unexpected bytes, left at stock");
        return false;
    }
    // SAFETY: verified instruction bytes before title threads run.
    if let Err(why) = unsafe { enginehook_seam::patch(base + STEP.0, &STEP.1, &STEP.2) } {
        tracing::warn!("fade_in: step patch failed ({why}), left at stock");
        return false;
    }
    // SAFETY: verified instruction bytes before title threads run.
    if let Err(why) = unsafe { enginehook_seam::patch(base + MASK.0, &MASK.1, &MASK.2) } {
        tracing::warn!("fade_in: mask patch failed ({why}), restoring step");
        // SAFETY: restoring verified step instruction.
        let _ = unsafe { enginehook_seam::patch(base + STEP.0, &STEP.2, &STEP.1) };
        return false;
    }
    tracing::info!("fade_in: 15-frame streaming fade installed (ENGINEHOOK_FADE_IN=0 for stock)");
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_in_switch_defaults_on_and_honors_off_words() {
        assert!(wanted(None));
        assert!(wanted(Some("1")));
        assert!(wanted(Some("on")));
        for off in ["0", "off", "false", "no", "engine", "game", "stock", ""] {
            assert!(!wanted(Some(off)), "{off:?}");
        }
    }
}
