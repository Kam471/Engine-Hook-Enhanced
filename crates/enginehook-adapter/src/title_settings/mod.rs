//! Seam `policy/title-settings`: the title's own quality levels read and
//! asked the way its own settings menu asks them.
//!
//! The settings manager's update (vtable slot +0x18, once per frame on the title's
//! update thread) is detoured at its entry. With a request from the F10 menu
//! waiting (`enginehook_settings::hub`), the hook copies the manager's current
//! wrapper (+0x848, 0x6F8 bytes), stores the asked levels into the copy's
//! collection (+0x450) and hands it to the title's request: the title compares it
//! with the current one and, when it differs, queues it (+0xF40, flag +0x2488) or,
//! for a change that needs the title's frame reset, parks it (+0x1638, flag
//! +0x248B; the render thread applies it at a frame boundary). The update then
//! runs unchanged and applies it as the title's menu would.
//!
//! In a played frame the title does not call that update. There the same work is
//! done at the frame's one call of the update thread's meeting with the render
//! thread, and a queued request is applied as the update applies it.
//!
//! What the player set before the start does not come this way: it is in the
//! title's first apply (`policy/profile-override`), before the title makes what
//! depends on it.
//!
//! The draw distance has a second home. The apply copies the member to a global
//! the world reads each frame, and the title's world start puts 1.0 back there
//! afterwards, so the settings said 0.5 and the world used 1.0. The one call
//! of that start is redirected: it runs, then the user's choice is put back.
//!
//! The levels are read for the menu from the same collection, at the same
//! point, only while the menu shows the Graphics tab.
//!
//! Cost: one update is two relaxed loads when nothing waits; the copy is
//! made only for a request.

pub mod decode;
#[cfg(windows)]
pub(crate) mod hooks;
#[cfg(windows)]
mod install;
#[cfg(windows)]
mod hud_picture;
#[cfg(windows)]
mod menu_picture;
#[cfg(windows)]
pub mod overlay;
pub mod unlocked;
#[cfg(all(test, windows))]
#[path = "tests/overlay_cost.rs"]
mod overlay_cost_tests;
#[cfg(test)]
mod tests;

#[cfg(windows)]
pub use hooks::{booted, reset_unwaited};
#[cfg(windows)]
pub use install::{audit, install, install_table};

/// The title's own values (raw, by knob index) in `wrapper`; `None` before
/// [`install`] or for a wrapper too short.
#[cfg(windows)]
pub fn levels_in(wrapper: &[u8]) -> Option<[u32; enginehook_settings::knobs::KNOB_COUNT]> {
    let layout = hooks::LAYOUT.get()?;
    (wrapper.len() >= layout.wrapper_len).then(|| hooks::levels_of(wrapper, layout))
}

/// Where the settings collection is in a wrapper; `None` before [`install`].
#[cfg(windows)]
pub fn collection() -> Option<usize> {
    hooks::LAYOUT.get().map(|layout| layout.collection)
}

use enginehook_contract::refusal::Refusal;

/// Seam name.
pub const SEAM: &str = "policy/title-settings";

enginehook_telemetry::counters! {
    pub UPDATES_SERVED = "policy/title-settings/updates-served";
    pub REQUESTS = "policy/title-settings/requests";
    pub REQUESTS_CHANGED = "policy/title-settings/requests-changed";
    pub REQUESTS_HELD = "policy/title-settings/requests-held";
    pub WORLD_SCALES = "policy/title-settings/world-scales";
}

/// The site table does not parse.
pub const BAD_TABLE: Refusal = Refusal::new("title-settings-site-table");
/// The image is not the one the rows were measured on.
pub const BAD_IMAGE: Refusal = Refusal::new("title-settings-image-mismatch");
/// A row is malformed or the table lacks one of the contract's rows.
pub const BAD_ROW: Refusal = Refusal::new("title-settings-site-row");
/// The loaded bytes differ from a row.
pub const BAD_BYTES: Refusal = Refusal::new("title-settings-site-bytes");
/// The detour writer failed.
pub const PATCH_FAILED: Refusal = Refusal::new("title-settings-patch-failed");
/// The detour ran before its trampoline was stored.
pub const NOT_INSTALLED: Refusal = Refusal::new("title-settings-not-installed");
