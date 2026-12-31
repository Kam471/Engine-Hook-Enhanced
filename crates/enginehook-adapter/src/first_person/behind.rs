//! How wide the view from behind sees, on foot and in vehicles. After EngineHook
//! Revamped's `tern_options/view.rs` (v0.1.4), itself after Darner's
//! `engine/view_angle.rs` (both GPL-3.0-or-later). The angle is changed where the
//! frame's camera is handed on ([`super::lens`]), in the frame's own copy.

use std::sync::atomic::{AtomicUsize, Ordering::Acquire};

/// The image, once its places were compared; 0: nothing is done.
pub(super) static IMAGE: AtomicUsize = AtomicUsize::new(0);

/// The function that answers the title's view object: the row `view_state`.
const VIEW_STATE: usize = 0x507_3c20;
const VIEW_VTABLE: usize = 0x65b_7d70;
const VIEW_MODE: usize = 0x98;
const FROM_BEHIND: u32 = 0;
/// The director of the player's own cameras, against scripted ones and cutscenes.
const GAMEPLAY_VTABLE: usize = 0x65b_6020;
const GAMEPLAY: usize = 0x99f_ece8;
const DIRECTOR: usize = 0x98c_14e8;
const DIRECTORS: usize = 0x98c_14f4;
const CAMERA: usize = 0x98c_1580;
const CAMERA_CLASS: usize = 0x98c_1590;
const CAMERAS: usize = 0x98c_15b4;
/// The height of the picture in a camera frame, degrees, and where a director
/// keeps its frame.
const ANGLE: usize = 0x50;
const FRAME: usize = 0x180;

/// The title's angle `native` for a view that sees `across` degrees of a 16:9
/// picture where the title's own has 54 degrees of height: a zoom keeps its
/// proportion. `None`: it stays.
pub(super) fn adjusted(native: f32, across: f32) -> Option<f32> {
    if !(70.0..=120.0).contains(&across) || !(1.0..=130.0).contains(&native) {
        return None;
    }
    let half_tan = |degrees: f32| (f64::from(degrees).to_radians() * 0.5).tan();
    let scale = half_tan(across) * (9.0 / 16.0) / half_tan(54.0);
    let height = (2.0 * (half_tan(native) * scale).atan()).to_degrees() as f32;
    (1.0..=130.0).contains(&height).then_some(height)
}

/// The angle of the title's frame when it is the view from behind the player's
/// character, alone, and no scripted camera or cutscene.
///
/// # Safety
/// `base` is the image of build b99f876b, on the thread that updates its
/// cameras, between their selection and the hand-over.
unsafe fn native(base: usize) -> Option<f32> {
    // SAFETY: the globals just written by this same update; the title holds the
    // objects they name for its length.
    unsafe {
        let word = |at: usize| (at as *const usize).read();
        let number = |at: usize| (at as *const u32).read();
        let (director, camera) = (word(base + DIRECTOR), word(base + CAMERA));
        let alone = number(base + DIRECTORS) == 1 && number(base + CAMERAS) == 1;
        if !alone || director == 0 || camera == 0 || director != word(base + GAMEPLAY) || !matches!(number(base + CAMERA_CLASS), 0x1f13_c983 | 0xa2e9_2989) {
            return None;
        }
        let shows = word(director) == base + GAMEPLAY_VTABLE
            && number(director + 0x258) == 1
            && ((director + 0x25e) as *const u8).read() == 0
            && word(director + 0x238) == camera
            && word(director + 0x910) == camera;
        if !shows {
            return None;
        }
        let view = std::mem::transmute::<usize, extern "system" fn() -> usize>(base + VIEW_STATE)();
        if view == 0 || word(view) != base + VIEW_VTABLE || number(view + VIEW_MODE) != FROM_BEHIND {
            return None;
        }
        Some(((director + FRAME + ANGLE) as *const f32).read())
    }
}

/// The view from behind: widens `angle`, the frame's own, to `across` degrees
/// (0: not chosen, nothing is looked at). Whether it is that view.
///
/// # Safety
/// On the title's camera thread, right before the frame is handed on.
pub(super) unsafe fn widen(angle: &mut f32, across: u8) -> bool {
    let base = IMAGE.load(Acquire);
    if across == 0 || base == 0 {
        return false;
    }
    // SAFETY: by contract; the image's places were compared.
    let Some(native) = (unsafe { native(base) }) else { return false };
    // Another number is a later change of the title's, or a frame of ours that
    // it uses again: neither is taken for its own angle.
    if angle.to_bits() == native.to_bits()
        && let Some(height) = adjusted(native, f32::from(across))
    {
        *angle = height;
    }
    true
}
