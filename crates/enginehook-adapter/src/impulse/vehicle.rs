//! The vehicle the player is in, by the title's own tables (build 1.0.2.1),
//! read only. From Tequila v1.0.0's `tequila-input/src/vehicle.rs`
//! (GPL-3.0-or-later). Every pointer is looked at before it is followed.

const LOCAL_PLAYER: usize = 0x0ab5_6e38;
const ENTITY_TYPE_VEHICLE: u8 = 2;
const ENTITY_TYPE_PED: u8 = 3;
const INVALID_HANDLE_IDX: u32 = 0x0001_ffff;
const PED_COMP_STRIDE: usize = 0x0abb_eecc;
const PED_COMP_MAP: usize = 0x0abb_eed8;
const PED_COMP_POOLS: usize = 0x0abb_eee8;
const PED_COMP_VEH_ALT: usize = 0x46;
const PED_COMP_VEHICLE: usize = 0x47;
const PED_IN_VEHICLE_BIT: u32 = 0x20;

fn ptr_ok(at: u64) -> bool {
    at >= 0x1_0000 && (at >> 47) == 0 && (at & 3) == 0
}

fn ptr_ok_u16(at: u64) -> bool {
    at >= 0x1_0000 && (at >> 47) == 0 && (at & 1) == 0
}

unsafe fn ecs_slot_with_size(
    ent_idx: usize,
    stride: usize,
    map: u64,
    pools: u64,
    comp_id: usize,
) -> Option<(u64, u64)> {
    if ent_idx >= 0x1_0000
        || stride == 0
        || stride > 0x400
        || comp_id >= stride
        || !ptr_ok_u16(map)
        || !ptr_ok(pools)
    {
        return None;
    }
    // SAFETY: pointer-checked tables, `comp_id < stride`.
    unsafe {
        let slot = (map as *const u16)
            .add(ent_idx * stride + comp_id)
            .read_unaligned();
        if slot == 0xffff {
            return None;
        }
        let pool_base = ((pools + (comp_id * 16) as u64) as *const u64).read_unaligned();
        let elem_size = ((pools + (comp_id * 16 + 8) as u64) as *const u64).read_unaligned();
        if !ptr_ok(pool_base) || !(1..=0x4_0000).contains(&elem_size) {
            return None;
        }
        let comp = pool_base.checked_add(u64::from(slot).checked_mul(elem_size)?)?;
        ptr_ok(comp).then_some((comp, elem_size))
    }
}

unsafe fn ped_comp(base: usize, ped_handle: u32, comp_id: usize) -> Option<u64> {
    if (ped_handle & 0x003e_0000) != 0x0006_0000 {
        return None;
    }
    // SAFETY: `.data` globals of build 1.0.2.1.
    unsafe {
        let stride = ((base + PED_COMP_STRIDE) as *const u32).read_unaligned() as usize;
        let map = ((base + PED_COMP_MAP) as *const u64).read_unaligned();
        let pools = ((base + PED_COMP_POOLS) as *const u64).read_unaligned();
        ecs_slot_with_size(
            (ped_handle & INVALID_HANDLE_IDX) as usize,
            stride,
            map,
            pools,
            comp_id,
        )
        .map(|(component, _)| component)
    }
}

unsafe fn vehicle_ped_is_in(base: usize, player: u64, ped_handle: u32) -> Option<u64> {
    // SAFETY: checked player ped and vehicle components.
    unsafe {
        if ((player + 0x30) as *const u8).read() != ENTITY_TYPE_PED {
            return None;
        }
        if let Some(comp) = ped_comp(base, ped_handle, PED_COMP_VEHICLE) {
            let flags = ((comp + 0x10) as *const u32).read_unaligned();
            let veh = ((comp + 0x898) as *const u64).read_unaligned();
            if flags & PED_IN_VEHICLE_BIT != 0
                && ptr_ok(veh)
                && ((veh + 0x30) as *const u8).read() == ENTITY_TYPE_VEHICLE
            {
                return Some(veh);
            }
        }
        if let Some(comp) = ped_comp(base, ped_handle, PED_COMP_VEH_ALT)
            && ((comp + 0xdb2) as *const u8).read() & 1 != 0
        {
            let veh = ((comp + 0xda0) as *const u64).read_unaligned();
            if ptr_ok(veh) && ((veh + 0x30) as *const u8).read() == ENTITY_TYPE_VEHICLE {
                return Some(veh);
            }
        }
        None
    }
}

/// The vehicle the player is in, and its handle.
///
/// # Safety
/// `base` is the 1.0.2.1 image; on the game's script thread.
pub(super) unsafe fn players_vehicle(base: usize) -> Option<(u64, u32)> {
    // SAFETY: `.data` globals of the image, each pointer checked before it is read through.
    unsafe {
        let player = ((base + LOCAL_PLAYER) as *const u64).read_unaligned();
        if !ptr_ok(player) {
            return None;
        }
        let ped_handle = ((player + 0x9c) as *const u32).read_unaligned();
        let vehicle = vehicle_ped_is_in(base, player, ped_handle)? & !0x0f;
        Some((vehicle, ((vehicle + 0x9c) as *const u32).read_unaligned()))
    }
}

/// A component of the vehicle `handle` by the vehicles' table (`table`: its stride, map and pools), and its size.
///
/// # Safety
/// `base` is the 1.0.2.1 image.
pub(super) unsafe fn vehicle_component(base: usize, handle: u32, table: [usize; 3], comp_id: usize) -> Option<(u64, u64)> {
    if (handle & 0x003e_0000) != 0x0004_0000 {
        return None;
    }
    // SAFETY: `.data` globals of the image.
    unsafe {
        let stride = ((base + table[0]) as *const u32).read_unaligned() as usize;
        let map = ((base + table[1]) as *const u64).read_unaligned();
        let pools = ((base + table[2]) as *const u64).read_unaligned();
        ecs_slot_with_size((handle & INVALID_HANDLE_IDX) as usize, stride, map, pools, comp_id)
    }
}
