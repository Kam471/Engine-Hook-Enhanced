//! The hardware device of a card without AGS (AMD plain, NVIDIA, Intel):
//! made by `D3D12CreateDevice`, with no vendor library loaded. The translator
//! emits no driver-extension intrinsic for it.

use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL;
use windows::Win32::Graphics::Direct3D12::ID3D12Device;
use windows::Win32::Graphics::Dxgi::IDXGIAdapter1;

use crate::error::{Error, Result, Step};

/// Creates the device on `adapter` at `level`; the
/// extension bits are none. A device with other lane counts than the column's,
/// and a card without the atomics the
/// title's programs use where some lack them, are refused by name
/// ([`crate::gpu_build`]).
pub(super) fn create(adapter: &IDXGIAdapter1, level: D3D_FEATURE_LEVEL) -> Result<(ID3D12Device, u32)> {
    let card = crate::gpu_build::card();
    tracing::info!("device open starts: the driver walks its shader cache, this may take seconds");
    let started = std::time::Instant::now();
    let device = super::plain_device(adapter, level)?;
    tracing::info!(open_ms = started.elapsed().as_millis() as u64, "device made without AGS ({})", card.name);
    if card.lanes.is_some() {
        // An unanswered query is no 32 lanes either: the same stop.
        let (least, most) = super::start::lanes(&device).unwrap_or((0, 0));
        if let Some(shape) = card.lane_refusal(least, most) {
            // The maker is what DXGI says, and a DLL beside the program can change
            // that answer (OptiScaler's `Dxgi` spoofing). The lanes are the driver's.
            tracing::error!(least, most, "the card is not what it calls itself, or its driver is of another kind");
            super::start::device(&device);
            return Err(Error::Unsupported { step: Step::DeviceCreation, shape });
        }
    }
    if card.asks_long_atomics
        && let Some(shape) = card.atomics_refusal(super::start::long_atomics(&device))
    {
        // The stop report of a refused card says what the card is.
        super::start::device(&device);
        return Err(Error::Unsupported { step: Step::DeviceCreation, shape });
    }
    Ok((device, 0))
}
