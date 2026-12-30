//! Small, fail-closed metadata index for Beer raw-reflection descriptors.
//! No COM pointers or live descriptor handles are retained here.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};
use windows::Win32::Graphics::Direct3D12::{
    D3D12_CPU_DESCRIPTOR_HANDLE, D3D12_RESOURCE_DIMENSION_TEXTURE2D, D3D12_SRV_DIMENSION_TEXTURE2D,
    D3D12_UAV_DIMENSION_TEXTURE2D, ID3D12Resource,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct View {
    pub id: usize,
    pub format: i32,
    pub width: u32,
    pub height: u32,
    pub uav: bool,
}

use super::identity::{IdentityHeap, get};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT_R11G11B10_FLOAT, DXGI_FORMAT_R16G16_FLOAT, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R32_UINT,
};
use windows::core::Interface;

#[derive(Default)]
struct Maps {
    // Source descriptors in the native CPU-only staging heap (or native handles).
    cpu: HashMap<usize, View>,
    // Entries in the visible GPU heap. Direct writes and table fills differ.
    gpu: HashMap<u32, (Option<u32>, View)>,
}
static SLOTS: LazyLock<Mutex<Maps>> = LazyLock::new(|| Mutex::new(Maps::default()));
fn slots() -> std::sync::MutexGuard<'static, Maps> {
    SLOTS.lock().unwrap_or_else(PoisonError::into_inner)
}
fn position(dst: usize) -> (usize, Option<u32>) {
    if let Some(h) = get()
        && let Some(i) = h.plan().index_of(dst)
    {
        (h.staging_cpu(i).ptr, Some(i))
    } else {
        (dst, None)
    }
}
fn put<K: Eq + std::hash::Hash, V>(map: &mut HashMap<K, V>, k: K, v: Option<V>) {
    if let Some(v) = v {
        map.insert(k, v);
    } else {
        map.remove(&k);
    }
}
fn replace(m: &mut Maps, dst: usize, v: Option<View>) {
    let (key, visible) = position(dst);
    put(&mut m.cpu, key, v);
    if let Some(i) = visible {
        put(&mut m.gpu, i, v.map(|v| (None, v)));
    }
}
pub(crate) fn written(dst: usize) {
    if crate::streamline::raw_wanted() {
        replace(&mut slots(), dst, None);
    }
}
pub(crate) fn created(
    dst: usize,
    resource: Option<&ID3D12Resource>,
    format: i32,
    dimension: i32,
    uav: bool,
) {
    // place() already invalidated the previous mapping.
    if !crate::streamline::raw_wanted() {
        return;
    }
    if uav {
        if dimension != D3D12_UAV_DIMENSION_TEXTURE2D.0 || format != DXGI_FORMAT_R32_UINT.0 {
            return;
        }
    } else if dimension != D3D12_SRV_DIMENSION_TEXTURE2D.0
        // The samples (of solid things; water and glass may have the other), how far
        // rays went, and whose they are.
        || ![DXGI_FORMAT_R11G11B10_FLOAT, DXGI_FORMAT_R16G16B16A16_FLOAT, DXGI_FORMAT_R16G16_FLOAT, DXGI_FORMAT_R32_UINT].iter().any(|known| known.0 == format)
    {
        return;
    }
    let Some(r) = resource else { return };
    // SAFETY: valid for descriptor creation, no retained reference.
    let d = unsafe { r.GetDesc() };
    if d.Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE2D
        || d.DepthOrArraySize != 1
        || d.MipLevels != 1
        || d.SampleDesc.Count != 1
        || d.Width > 8192
        || d.Height > 8192
    {
        return;
    }
    let view = View {
        id: r.as_raw() as usize,
        format,
        width: d.Width as u32,
        height: d.Height,
        uav,
    };
    replace(&mut slots(), dst, Some(view));
}
pub(crate) fn copied(src: usize, dst: usize, count: u32) {
    if !crate::streamline::raw_wanted() {
        return;
    }
    let mut m = slots();
    for delta in (0..count as usize).map(|i| i * 32) {
        let v = m.cpu.get(&position(src + delta).0).copied();
        replace(&mut m, dst + delta, v);
    }
}
pub(crate) fn filled(
    heap: &IdentityHeap,
    table: u32,
    words: &[(u32, u32)],
    sources: &[D3D12_CPU_DESCRIPTOR_HANDLE],
    shared: bool,
) {
    if !crate::streamline::raw_wanted() {
        return;
    }
    let mut m = slots();
    for (&(dst, _), src) in words.iter().zip(sources) {
        let v = m.cpu.get(&src.ptr).copied();
        if shared {
            put(&mut m.cpu, heap.staging_cpu(dst).ptr, v);
        }
        put(&mut m.gpu, dst, v.map(|v| (Some(table), v)));
    }
}
pub(crate) fn lookup(root_word: u32, offset: u32) -> Option<View> {
    if root_word % 32 != 0 || !crate::streamline::raw_wanted() {
        return None;
    }
    let table = root_word / 32;
    let (base, v) = slots().gpu.get(&table.checked_add(offset)?).copied()?;
    base.is_none_or(|b| b == table).then_some(v)
}
#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn unrelated_writes_remove_the_old_reflection_slot() {
        let mut m = Maps::default();
        let v = View {
            id: 17,
            format: 42,
            width: 1920,
            height: 1080,
            uav: true,
        };
        put(&mut m.gpu, 30, Some((Some(15), v)));
        assert_eq!(m.gpu.get(&30), Some(&(Some(15), v)));
        put(&mut m.gpu, 30, None);
        assert!(m.gpu.is_empty());
    }
}
