use super::*;

pub(super) extern "system" fn device_info(this: *const Device) -> *const DeviceInfo {
    unsafe { &(*this).info }
}
pub(super) extern "system" fn device_status(this: *const Device) -> u32 {
    let device = unsafe { &*this };
    if device.hub().is_connected(device.index) {
        STATUS_CONNECTED
    } else {
        0
    }
}
#[repr(C)]
pub(super) struct BatteryState {
    pub(super) charge_rate: f32,
    pub(super) max_charge_rate: f32,
    pub(super) remaining_capacity: f32,
    pub(super) full_charge_capacity: f32,
    pub(super) status: i32,
}

/// The battery of the device's pad as the poll last noted it (one atomic
/// load); the one pad answers for the first pad that says one.
pub(super) extern "system" fn battery_state(this: *const Device, out: *mut BatteryState) {
    use enginehook_pads::battery as pad_battery;
    if out.is_null() {
        return;
    }
    let device = unsafe { &*this };
    let battery = if device.index < PADS {
        pad_battery::of(device.index)
    } else if device.hub().one_pad && device.index == FALLBACK {
        pad_battery::first()
    } else {
        None
    };
    unsafe { out.write(battery::answer(battery)) };
}

pub(super) extern "system" fn motor_powered_on(_: *const Device, _motor: u32) -> bool {
    false
}

pub(super) extern "system" fn exclusive_raw_access(_: *const Device, _timeout_us: u64) -> bool {
    false
}

/// The game's own strong shakes in the log, one in two seconds and the first 60,
/// and when it asks for rest again: whether a pad that will not stop does what
/// the game wants or is stuck.
fn strong_said(levels: [f32; 4], motors: Motors) {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    static SAID: Mutex<(u32, Option<Instant>, bool)> = Mutex::new((0, None, false));
    let strong = levels[0].max(levels[1]) >= 0.5;
    let rest = levels.iter().all(|level| *level <= 0.0);
    if !strong && !rest {
        return;
    }
    let mut said = SAID.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (count, last, shaking) = &mut *said;
    if strong && *count < 60 && last.is_none_or(|at| at.elapsed() >= Duration::from_secs(2)) {
        (*count, *last, *shaking) = (*count + 1, Some(Instant::now()), true);
        tracing::info!(low = levels[0], high = levels[1], left = levels[2], right = levels[3], sent_low = motors.low, sent_high = motors.high, "rumble: the game asks for a strong shake");
    } else if rest && std::mem::take(shaking) {
        tracing::info!("rumble: the game asks for rest");
    }
}

pub(super) extern "system" fn set_rumble(this: *const Device, params: *const [f32; 4]) {
    let device = unsafe { &*this };
    let one_pad = device.hub().one_pad;
    if device.index >= PADS && !(one_pad && device.index == FALLBACK) {
        return;
    }
    let levels = if params.is_null() {
        [0.0; 4]
    } else {
        unsafe { *params }
    };
    // The host write (to the pad's driver or a HID output report) happens on
    // the poll thread at its next poll, at most `POLL` later.
    let motors = Motors::of(levels, enginehook_pads::settings::trigger_motors()).scaled(
        enginehook_pads::settings::rumble_gain() * f32::from(enginehook_settings::hub::rumble()) / 100.0,
        enginehook_pads::settings::trigger_rumble_gain(),
    );
    strong_said(levels, motors);
    device.hub().request_rumble(device.index, motors);
}
pub(super) extern "system" fn unsupported<const SLOT: usize>(_: *const c_void) -> HRESULT {
    tracing::warn!(
        slot = format_args!("{SLOT:#x}"),
        "input device method not implemented"
    );
    E_NOTIMPL
}

pub(super) extern "system" fn beyond_input<const SLOT: usize>(_: *const c_void) -> HRESULT {
    tracing::warn!(
        slot = format_args!("{SLOT:#x}"),
        "input object method not implemented"
    );
    E_NOTIMPL
}

pub(super) extern "system" fn beyond_device<const SLOT: usize>(_: *const c_void) -> HRESULT {
    tracing::warn!(
        slot = format_args!("{SLOT:#x}"),
        "input device method not implemented"
    );
    E_NOTIMPL
}

pub(super) extern "system" fn beyond_reading<const SLOT: usize>(_: *const c_void) -> usize {
    tracing::warn!(
        slot = format_args!("{SLOT:#x}"),
        "input reading method not implemented"
    );
    0
}

pub(super) static DEVICE: Table<29> = Table([
    no_interface as *const (),
    add_ref as *const (),
    add_ref as *const (),
    device_info as *const (),
    device_status as *const (),
    battery_state as *const (),
    unsupported::<0x30> as *const (),
    motor_powered_on as *const (),
    unsupported::<0x40> as *const (),
    unsupported::<0x48> as *const (),
    set_rumble as *const (),
    unsupported::<0x58> as *const (),
    unsupported::<0x60> as *const (),
    unsupported::<0x68> as *const (),
    unsupported::<0x70> as *const (),
    unsupported::<0x78> as *const (),
    unsupported::<0x80> as *const (),
    unsupported::<0x88> as *const (),
    unsupported::<0x90> as *const (),
    unsupported::<0x98> as *const (),
    exclusive_raw_access as *const (),
    beyond_device::<0xa8> as *const (),
    beyond_device::<0xb0> as *const (),
    beyond_device::<0xb8> as *const (),
    beyond_device::<0xc0> as *const (),
    beyond_device::<0xc8> as *const (),
    beyond_device::<0xd0> as *const (),
    beyond_device::<0xd8> as *const (),
    beyond_device::<0xe0> as *const (),
]);
