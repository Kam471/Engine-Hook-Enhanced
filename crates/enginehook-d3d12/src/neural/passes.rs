//! The textures of our own that the neural model works with.
//!
//! Every texture of this module rests in the enhanced layout `COMMON`
//! ([`Is::Home`]) between lists.
//!
//! From Darner's `render/passes.rs` (GPL-3.0-or-later).

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

use super::failed;

/// What a texture is at in a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Is {
    /// `COMMON`: where lists find and leave it.
    Home,
    /// They write it.
    Written,
}

impl Is {
    fn uses(self) -> (D3D12_BARRIER_SYNC, D3D12_BARRIER_ACCESS, D3D12_BARRIER_LAYOUT) {
        match self {
            Is::Home => (D3D12_BARRIER_SYNC_ALL, D3D12_BARRIER_ACCESS_COMMON, D3D12_BARRIER_LAYOUT_COMMON),
            Is::Written => (D3D12_BARRIER_SYNC_COMPUTE_SHADING, D3D12_BARRIER_ACCESS_UNORDERED_ACCESS, D3D12_BARRIER_LAYOUT_UNORDERED_ACCESS),
        }
    }
}

/// All of each texture goes from one to the other.
pub fn turn(list: &ID3D12GraphicsCommandList7, textures: &[&ID3D12Resource], from: Is, to: Is) {
    let ((sync, access, layout), after) = (from.uses(), to.uses());
    let one = |texture: &&ID3D12Resource| D3D12_TEXTURE_BARRIER {
        SyncBefore: sync,
        SyncAfter: after.0,
        AccessBefore: access,
        AccessAfter: after.1,
        LayoutBefore: layout,
        LayoutAfter: after.2,
        // SAFETY: a borrowed pointer the barrier never releases.
        pResource: unsafe { std::mem::transmute_copy(*texture) },
        Subresources: D3D12_BARRIER_SUBRESOURCE_RANGE { IndexOrFirstMipLevel: u32::MAX, ..Default::default() },
        Flags: D3D12_TEXTURE_BARRIER_FLAG_NONE,
    };
    let all: Vec<_> = textures.iter().map(one).collect();
    if !all.is_empty() {
        crate::texture::layout::record(list, &all);
    }
}

/// The format a program reads or writes a texture in that was made in `format`: numbers as they are for one without a kind, depth as a number.
pub fn plain(format: DXGI_FORMAT) -> DXGI_FORMAT {
    match format {
        DXGI_FORMAT_R32G32B32A32_TYPELESS => DXGI_FORMAT_R32G32B32A32_FLOAT,
        DXGI_FORMAT_R16G16B16A16_TYPELESS => DXGI_FORMAT_R16G16B16A16_FLOAT,
        DXGI_FORMAT_R32G32_TYPELESS => DXGI_FORMAT_R32G32_FLOAT,
        DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_D32_FLOAT_S8X24_UINT => DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS,
        DXGI_FORMAT_R10G10B10A2_TYPELESS => DXGI_FORMAT_R10G10B10A2_UNORM,
        DXGI_FORMAT_R8G8B8A8_TYPELESS | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => DXGI_FORMAT_R8G8B8A8_UNORM,
        DXGI_FORMAT_B8G8R8A8_TYPELESS | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => DXGI_FORMAT_B8G8R8A8_UNORM,
        DXGI_FORMAT_R16G16_TYPELESS => DXGI_FORMAT_R16G16_FLOAT,
        DXGI_FORMAT_R32_TYPELESS | DXGI_FORMAT_D32_FLOAT => DXGI_FORMAT_R32_FLOAT,
        DXGI_FORMAT_R24G8_TYPELESS | DXGI_FORMAT_D24_UNORM_S8_UINT => DXGI_FORMAT_R24_UNORM_X8_TYPELESS,
        DXGI_FORMAT_R8G8_TYPELESS => DXGI_FORMAT_R8G8_UNORM,
        DXGI_FORMAT_R16_TYPELESS | DXGI_FORMAT_D16_UNORM => DXGI_FORMAT_R16_UNORM,
        DXGI_FORMAT_R8_TYPELESS => DXGI_FORMAT_R8_UNORM,
        other => other,
    }
}

/// A texture of ours, at home; `written`: programs write it.
pub fn texture(device: &ID3D12Device, [width, height]: [u32; 2], format: DXGI_FORMAT, written: bool) -> Result<ID3D12Resource, String> {
    let desc = D3D12_RESOURCE_DESC1 {
        Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
        Width: width.into(),
        Height: height,
        DepthOrArraySize: 1,
        MipLevels: 1,
        Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Flags: if written { D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS } else { D3D12_RESOURCE_FLAG_NONE },
        ..Default::default()
    };
    let properties = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let device: ID3D12Device10 = device.cast().map_err(failed("a device that knows layouts"))?;
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: a plain creation; the descriptions live for the call.
    unsafe { device.CreateCommittedResource3(&properties, D3D12_HEAP_FLAG_NONE, &desc, D3D12_BARRIER_LAYOUT_COMMON, None, None, None, &mut made) }
        .map_err(failed("a texture of ours"))?;
    made.ok_or_else(|| "no texture of ours".into())
}

/// A texture as a program sees it: which, and in what format (one it was made for).
pub type Seen<'a> = (&'a ID3D12Resource, DXGI_FORMAT);

