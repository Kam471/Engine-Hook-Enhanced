//! Whether the card is a small one (8 GB and less), told to the memory gauge
//! before its first reading ([`enginehook_core::budget::Room::SMALL`]).
//!
//! On such a card the title may use 0.75 GiB more of what Windows gives it, and
//! Windows is told to keep the frame's targets on the card
//! ([`crate::residency::reserve`]). Nothing changes on a larger card, nor on
//! one that has no memory of its own.
//!
//! `ENGINEHOOK_SMALL_CARD=0` turns it off, `1` on for any card: to compare the
//! two on one PC.

use enginehook_core::budget::{GAUGE, small_card};
use windows::Win32::Graphics::Direct3D12::{D3D12_FEATURE_ARCHITECTURE, D3D12_FEATURE_DATA_ARCHITECTURE, ID3D12Device};

/// What was asked for, else what the card's own memory says.
fn rule(asked: Option<&str>, card: Option<u64>, shared: bool) -> bool {
    match asked.map(str::trim) {
        Some("1") => true,
        Some("0") => false,
        _ => !shared && card.is_some_and(small_card),
    }
}

/// Reads the card and tells the gauge.
pub(crate) fn look(device: &ID3D12Device, card: Option<u64>) {
    let mut kind = D3D12_FEATURE_DATA_ARCHITECTURE::default();
    // SAFETY: a live device, and a live structure of the size passed.
    let asked = unsafe {
        device.CheckFeatureSupport(D3D12_FEATURE_ARCHITECTURE, (&raw mut kind).cast(), size_of::<D3D12_FEATURE_DATA_ARCHITECTURE>() as u32)
    };
    // (A card that does not answer keeps the usual rules.)
    let shared = asked.is_err() || kind.UMA.as_bool();
    let small = rule(std::env::var("ENGINEHOOK_SMALL_CARD").ok().as_deref(), card, shared);
    GAUGE.set_small_card(small);
    tracing::info!(
        small,
        card_mib = card.unwrap_or(0) >> 20,
        free_mib = GAUGE.room().margin >> 20,
        "card memory: rules for cards of 8 GB and less (ENGINEHOOK_SMALL_CARD=0 turns them off)"
    );
}

#[cfg(test)]
mod tests {
    use super::rule;

    const MIB: u64 = 1 << 20;

    #[test]
    fn only_a_card_of_8_gb_or_less_with_memory_of_its_own_is_small() {
        let own = |mib: u64| rule(None, Some(mib * MIB), false);
        assert_eq!([5_954, 7_957, 8_188, 9_994, 12_049, 16_076].map(own), [true, true, true, false, false, false]);
        assert!(!rule(None, Some(4_096 * MIB), true), "the PC's own memory");
        assert!(!rule(None, None, false), "not known");
    }

    #[test]
    fn the_player_has_the_last_word() {
        assert!(rule(Some(" 1 "), Some(24_000 * MIB), true));
        assert!(!rule(Some("0"), Some(8_188 * MIB), false));
        assert!(rule(Some("what"), Some(8_188 * MIB), false), "neither: as if unset");
    }
}
