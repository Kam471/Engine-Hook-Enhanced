//! The shared state between the title's mixer haptics player (the adapter's
//! `haptics` module) and the DualSense output reports written here.
//!
//! While the USB audio player drives a DualSense's voice-coil actuators, its
//! output reports must stop asking for the pad's own rumble emulation: the
//! title's motor requests are played by the player as a low hum mixed into the
//! haptic stream instead. Triggers and the light bar stay under the title's
//! control.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static STREAMING: AtomicBool = AtomicBool::new(false);
/// The same over Bluetooth, and that the pad's speaker plays there too.
static BLUETOOTH: AtomicBool = AtomicBool::new(false);
static BLUETOOTH_SPEAKER: AtomicBool = AtomicBool::new(false);
/// Heavy (left) and light (right) grip motor, top eight bits of each.
static MOTORS: AtomicU32 = AtomicU32::new(0);

/// Whether a DualSense's actuators are being driven now, over either link.
pub fn streaming() -> bool {
    streaming_over(false) || streaming_over(true)
}

/// The same for one link: a pad on it must then leave its rumble emulation off.
pub fn streaming_over(bluetooth: bool) -> bool {
    if bluetooth { BLUETOOTH.load(Ordering::Acquire) } else { STREAMING.load(Ordering::Acquire) }
}

/// Turns the Bluetooth stream on or off, as [`set_streaming`].
pub fn set_bluetooth(on: bool) {
    if !on {
        MOTORS.store(0, Ordering::Relaxed);
        BLUETOOTH_SPEAKER.store(false, Ordering::Release);
    }
    BLUETOOTH.store(on, Ordering::Release);
}

/// Whether the Bluetooth pad's sound goes to its own speaker now.
pub fn bluetooth_speaker() -> bool {
    BLUETOOTH_SPEAKER.load(Ordering::Acquire)
}

pub fn set_bluetooth_speaker(on: bool) {
    BLUETOOTH_SPEAKER.store(on, Ordering::Release);
}

/// Turns haptic streaming on or off. Leaving it on without a live player would
/// mute ordinary rumble, so the player calls this only while its endpoint runs.
pub fn set_streaming(on: bool) {
    if !on {
        MOTORS.store(0, Ordering::Relaxed);
    }
    STREAMING.store(on, Ordering::Release);
}

static ENDED: AtomicBool = AtomicBool::new(false);

/// The game ends: whoever streams stops. Answers whether somebody did, so that
/// the caller gives the pad the time to hear of it.
pub fn end() -> bool {
    ENDED.store(true, Ordering::Release);
    streaming()
}

pub fn ended() -> bool {
    ENDED.load(Ordering::Acquire)
}

/// Remembers the grip motors the title asked for, for the haptics player's hum.
pub fn set_motors(heavy: u16, light: u16) {
    MOTORS.store(pack_motors(heavy, light), Ordering::Relaxed);
}

/// The grip motors as `(heavy, light)` levels from 0 to 1.
pub fn motors() -> (f32, f32) {
    let packed = MOTORS.load(Ordering::Relaxed);
    (
        f32::from((packed >> 8) as u8) / 255.0,
        f32::from(packed as u8) / 255.0,
    )
}

fn pack_motors(heavy: u16, light: u16) -> u32 {
    u32::from((heavy >> 8) & 0xff) << 8 | u32::from((light >> 8) & 0xff)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motor_levels_keep_the_high_byte_in_each_channel() {
        assert_eq!(pack_motors(0xff00, 0x8000), 0xff80);
        assert_eq!(pack_motors(0x0100, 0x0200), 0x0102);
        assert_eq!(pack_motors(0x00ff, 0x00ff), 0);
    }
}
