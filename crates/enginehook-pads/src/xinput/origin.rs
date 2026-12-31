//! What stands behind the pads XInput reads: devices of their own, or perhaps
//! a PlayStation pad that another program shows as an Xbox one. Read beside
//! its translation, every press of such a pad would count twice.
//!
//! Proved is the opposite, that no pad is a translation:
//! - each device behind XInput hangs from the PC's hardware. A program's pad
//!   (ViGEmBus, which DS4Windows and others use) has the ids of a real one,
//!   but hangs from a bus that is only software;
//! - no slot answers without such a device. Steam makes its pad inside our
//!   process, by standing in for the calls: there is no device at all;
//! - no program makes a PlayStation pad either: it may stand for the real one
//!   that is read too;
//! - neither Steam's overlay nor another XInput is in our process: with one
//!   of them the slots are not what Windows says. The one that lies beside the
//!   program in this fork's packages ([`HANDS_ON`]) only hands each call on to
//!   the system's and counts as that.
//!
//! What is not proved counts as a translation.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};

use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_IDW, CM_Get_Device_Interface_List_SizeW,
    CM_Get_Device_Interface_PropertyW, CM_Get_Parent, CM_LOCATE_DEVNODE_NORMAL,
    CM_Locate_DevNodeW, CR_BUFFER_SMALL, CR_SUCCESS,
};
use windows_sys::Win32::Devices::Properties::DEVPKEY_Device_InstanceId;
use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows_sys::core::GUID;

/// The interface class of every device XInput reads (`GUID_DEVINTERFACE_XUSB`).
const XUSB: GUID = GUID::from_u128(0xec87f1e3_c13b_4100_b5f7_8b84d54260cb);
/// No device hangs deeper; a longer way is not followed to its end.
const DEEPEST: usize = 48;

/// The devices behind XInput.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Devices {
    /// Not looked at since they last changed.
    Unknown,
    /// All on the PC's hardware, so many.
    Hardware(usize),
    /// At least one is made by a program or stands on a PlayStation pad, or a
    /// PlayStation pad is made by a program.
    Made,
}

/// Why a PlayStation pad is, or is not, read beside the pads of XInput.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// No pad of XInput is a translation of it.
    Apart,
    NotKnownYet,
    MadeByAProgram,
    MorePadsThanDevices,
    SteamOverlay,
    AnotherXInput,
}

impl Verdict {
    pub(crate) fn words(self) -> &'static str {
        match self {
            Verdict::Apart => "read beside the Xbox pad, which is a device of its own",
            Verdict::NotKnownYet => "not read: the devices behind XInput are being looked at",
            Verdict::MadeByAProgram => "not read: a program makes a pad, which may be one of them",
            Verdict::MorePadsThanDevices => "not read: an Xbox pad has no device, and may be one of them",
            Verdict::SteamOverlay => "not read: Steam's overlay is here and may show them as Xbox pads",
            Verdict::AnotherXInput => "not read: XInput is not the system's, and may show them as Xbox pads",
        }
    }
}

/// The device whose ids, its own first and then its parents' up to the root,
/// are `chain` is a piece of hardware (pure). A bus that is only software
/// hangs from the root of the tree; hardware from a device that PCI or the
/// firmware (ACPI) lists.
fn on_hardware(chain: &[String]) -> bool {
    let from = |id: &String, bus: &str| id.get(..bus.len()).is_some_and(|start| start.eq_ignore_ascii_case(bus));
    chain.iter().any(|id| from(id, r"PCI\") || from(id, r"ACPI\"))
}

/// The devices of these chains: those XInput reads, and the PlayStation pads
/// (pure).
fn devices(xinput: &[Vec<String>], playstation: &[Vec<String>]) -> Devices {
    let own = |chain: &Vec<String>| !chain.iter().any(|id| crate::playstation::in_path(id).is_some());
    if xinput.iter().chain(playstation).all(|chain| on_hardware(chain)) && xinput.iter().all(own) {
        Devices::Hardware(xinput.len())
    } else {
        Devices::Made
    }
}

/// Whether `slots` pads that XInput reads now may be translations (pure).
fn judge(devices: Devices, slots: usize, steam: bool, system: bool) -> Verdict {
    match devices {
        _ if steam => Verdict::SteamOverlay,
        _ if !system => Verdict::AnotherXInput,
        Devices::Unknown => Verdict::NotKnownYet,
        Devices::Made => Verdict::MadeByAProgram,
        Devices::Hardware(there) if slots > there => Verdict::MorePadsThanDevices,
        Devices::Hardware(_) => Verdict::Apart,
    }
}

/// Counts the changes of XInput's devices; what was seen before the last is
/// void.
static CHANGES: AtomicU64 = AtomicU64::new(1);
static SEEN: Mutex<(u64, Devices)> = Mutex::new((0, Devices::Unknown));
/// Windows tells of these devices coming and going. Without that nothing seen
/// can be trusted a moment later.
static NOTICED: AtomicBool = AtomicBool::new(false);

/// Windows calls this as a device comes or goes, on a thread of its own.
pub(crate) fn changed() {
    CHANGES.fetch_add(1, Ordering::AcqRel);
}

/// Looks at the devices, on the scanner's thread, for it can take
/// milliseconds; `true`: the list could not be read, so ask again.
fn scan() -> bool {
    static ASKED: LazyLock<bool> = LazyLock::new(|| crate::scan::notices(XUSB, changed));
    NOTICED.store(*ASKED, Ordering::Release);
    let now = CHANGES.load(Ordering::Acquire);
    let found = look();
    *SEEN.lock().unwrap_or_else(crate::kept) = (now, found);
    found == Devices::Unknown
}

/// Whether the `slots` pads that XInput reads now are none of the PlayStation
/// pads. Called at each poll: a lock and three questions to the loader.
pub(crate) fn verdict(slots: usize) -> Verdict {
    static WANTED: LazyLock<()> = LazyLock::new(|| crate::scan::want(scan));
    LazyLock::force(&WANTED);
    let (when, seen) = *SEEN.lock().unwrap_or_else(crate::kept);
    let current = NOTICED.load(Ordering::Acquire) && when == CHANGES.load(Ordering::Acquire);
    judge(if current { seen } else { Devices::Unknown }, slots, steam(), system_xinput())
}

/// [`verdict`] with the devices looked at here and now.
pub(crate) fn verdict_now(slots: usize) -> Verdict {
    judge(look(), slots, steam(), system_xinput())
}

/// Steam's overlay is in our process. It is what stands in for XInput, and it
/// can come at any time.
fn steam() -> bool {
    // SAFETY: a question about a terminated name; no reference is taken.
    !unsafe { GetModuleHandleW(windows_sys::w!("GameOverlayRenderer64.dll")) }.is_null()
}

/// The `xinput1_4.dll` of this fork's packages (30 December 2026, SHA-256
/// df1aca8b6bb6733d72542dbafe472994790e359315be00e237b6d2f9d65203d9): each of its
/// exports jumps to the system's of the same name. By its length and FNV-1a.
const HANDS_ON: (u64, u64) = (114_688, 0x7caf_5a51_5c40_1d01);

/// FNV-1a, 64 bits (pure).
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3))
}

/// The file `bytes` is the one that only hands calls on (pure).
fn hands_on(bytes: &[u8]) -> bool {
    bytes.len() as u64 == HANDS_ON.0 && fnv(bytes) == HANDS_ON.1
}

/// A window of this process is the one in front.
pub(crate) fn in_front() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut process = 0;
    // SAFETY: plain questions; no window answers with no process.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut process) };
    process == std::process::id()
}

/// The XInput we are linked to is the one in the system's folder, or the one of
/// our packages that hands on to it, and no other was asked for.
fn system_xinput() -> bool {
    static SYSTEM: LazyLock<bool> = LazyLock::new(|| {
        let (mut file, mut folder) = ([0u16; 1024], [0u16; 512]);
        // SAFETY: both buffers are given with their lengths; our own import
        // keeps the module for as long as we run.
        let (file_len, folder_len) = unsafe {
            let module = GetModuleHandleW(windows_sys::w!("xinput1_4.dll"));
            if module.is_null() {
                return false;
            }
            (
                GetModuleFileNameW(module, file.as_mut_ptr(), file.len() as u32) as usize,
                GetSystemDirectoryW(folder.as_mut_ptr(), folder.len() as u32) as usize,
            )
        };
        let text = |buffer: &[u16], len: usize| String::from_utf16_lossy(&buffer[..len.min(buffer.len())]);
        let file = text(&file, file_len);
        folder_len != 0 && in_folder(&file, &text(&folder, folder_len)) || std::fs::read(&file).is_ok_and(|bytes| hands_on(&bytes))
    });
    *SYSTEM && !crate::settings::shim()
}

/// `file` lies in `folder` itself (pure).
fn in_folder(file: &str, folder: &str) -> bool {
    file.rsplit_once('\\').is_some_and(|(parent, _)| parent.eq_ignore_ascii_case(folder.trim_end_matches('\\')))
}

/// The devices as they are now.
fn look() -> Devices {
    let Some(xinput) = paths() else { return Devices::Unknown };
    let mut playstation = crate::playstation::hid_paths();
    playstation.retain(|path| crate::playstation::in_path(&String::from_utf16_lossy(path)).is_some());
    let chains = |paths: &[Vec<u16>]| -> Vec<Vec<String>> { paths.iter().map(|path| chain(path)).collect() };
    devices(&chains(&xinput), &chains(&playstation))
}

type List = unsafe extern "system" fn(*const GUID, *const u16, *mut u16, u32, u32) -> u32;

/// `CM_Get_Device_Interface_ListW`, where the system has it. Looked up and never
/// linked: Wine 9, and so Proton 9, does not export it, and a call of a linked
/// one ends the program there.
fn list() -> Option<List> {
    static AT: LazyLock<Option<List>> = LazyLock::new(|| {
        // SAFETY: a library this program is linked to, and a terminated name; the
        // signature is the documented one.
        unsafe {
            let library = GetModuleHandleW(windows_sys::w!("cfgmgr32.dll"));
            let at = GetProcAddress(library, c"CM_Get_Device_Interface_ListW".as_ptr().cast())?;
            Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, List>(at))
        }
    });
    *AT
}

/// The paths of XInput's interfaces there are.
fn paths() -> Option<Vec<Vec<u16>>> {
    let ask = list()?;
    // The list can grow between the two questions.
    for _ in 0..8 {
        let mut len = 0;
        // SAFETY: plain questions, the buffer given with its length.
        let list = unsafe {
            if CM_Get_Device_Interface_List_SizeW(&mut len, &XUSB, std::ptr::null(), CM_GET_DEVICE_INTERFACE_LIST_PRESENT)
                != CR_SUCCESS
            {
                return None;
            }
            let mut list = vec![0u16; len as usize + 1];
            match ask(&XUSB, std::ptr::null(), list.as_mut_ptr(), len, CM_GET_DEVICE_INTERFACE_LIST_PRESENT)
            {
                CR_SUCCESS => list,
                CR_BUFFER_SMALL => continue,
                _ => return None,
            }
        };
        let names = list.split(|unit| *unit == 0).filter(|name| !name.is_empty());
        return Some(names.map(<[u16]>::to_vec).collect());
    }
    None
}

/// The ids of the device of the interface `path` and of all it hangs from.
/// A question that fails ends the chain: it then proves nothing.
fn chain(path: &[u16]) -> Vec<String> {
    let path: Vec<u16> = path.iter().copied().chain([0]).collect();
    let mut chain = Vec::new();
    let mut id = [0u16; 512];
    let (mut bytes, mut kind) = (size_of_val(&id) as u32, 0);
    let mut device = 0;
    // SAFETY: `path` is terminated, the buffer is given with its size, and a
    // device's id is a terminated text.
    let found = unsafe {
        CM_Get_Device_Interface_PropertyW(path.as_ptr(), &DEVPKEY_Device_InstanceId, &mut kind, id.as_mut_ptr().cast(), &mut bytes, 0)
            == CR_SUCCESS
            && CM_Locate_DevNodeW(&mut device, id.as_ptr(), CM_LOCATE_DEVNODE_NORMAL) == CR_SUCCESS
    };
    while found && chain.len() < DEEPEST {
        let mut parent = 0;
        // SAFETY: as above; a device that is gone answers an error.
        unsafe {
            if CM_Get_Device_IDW(device, id.as_mut_ptr(), id.len() as u32, 0) != CR_SUCCESS {
                break;
            }
            let end = id.iter().position(|unit| *unit == 0).unwrap_or(id.len());
            chain.push(String::from_utf16_lossy(&id[..end]));
            if CM_Get_Parent(&mut parent, device, 0) != CR_SUCCESS {
                break;
            }
        }
        device = parent;
    }
    chain
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(chain: &[&str]) -> Vec<String> {
        chain.iter().map(|id| (*id).to_owned()).collect()
    }

    const ROOTS: [&str; 5] =
        [r"PCI\VEN_1022&DEV_14DB\3&11&0&11", r"ACPI\PNP0A08\0", r"ACPI_HAL\PNP0C08\0", r"ROOT\ACPI_HAL\0000", r"HTREE\ROOT\0"];

    fn on_pc(own: &[&str]) -> Vec<String> {
        ids(&[own, &ROOTS].concat())
    }

    /// The ways of three real pads, as Windows lists them, and of others.
    fn wired() -> Vec<String> {
        on_pc(&[r"HID\VID_045E&PID_02FF&IG_00\a&1&6&0000", r"USB\VID_045E&PID_02FF&IG_00\00&00", r"USB\VID_045E&PID_0B12\30", r"USB\ROOT_HUB30\7&32"])
    }

    fn bluetooth() -> Vec<String> {
        on_pc(&[
            r"HID\{00001812-0000-1000-8000-00805f9b34fb}&Dev&VID_045e&PID_0b13&REV_0517&IG_00\e&87&0&0000",
            r"BTHLEDevice\{00001812-0000-1000-8000-00805f9b34fb}_Dev_VID&02045e_PID&0b13_REV&0517\d&1a&0&0016",
            r"BTHLE\Dev_00\c&35", r"BTH\MS_BTHLE\b&26&0&3", r"USB\VID_0A12&PID_0001\a&2a&0&14", r"USB\ROOT_HUB30\9&29",
        ])
    }

    fn wired_360() -> Vec<String> {
        on_pc(&[r"USB\VID_045E&PID_028E\8&1d&0&10", r"USB\ROOT_HUB30\7&32"])
    }

    /// ViGEmBus gives its pad the ids of the one above.
    fn made() -> Vec<String> {
        ids(&[r"USB\VID_045E&PID_028E\1&79f5d87&0&01", r"ROOT\SYSTEM\0001", r"HTREE\ROOT\0"])
    }

    fn dualsense() -> Vec<String> {
        on_pc(&[r"HID\VID_054C&PID_0CE6&MI_03\a&31&0&0000", r"USB\VID_054C&PID_0CE6&MI_03\9&22&3&0003", r"USB\VID_054C&PID_0CE6\8&1d&0&7", r"USB\ROOT_HUB30\7&32"])
    }

    /// What is said of a DualSense on USB beside these pads of XInput.
    fn told(chains: &[Vec<String>], slots: usize) -> Verdict {
        judge(devices(chains, &[dualsense()]), slots, false, true)
    }

    #[test]
    fn a_dualsense_is_read_beside_each_real_xbox_pad() {
        for pad in [wired(), bluetooth(), wired_360()] {
            assert_eq!(told(std::slice::from_ref(&pad), 1), Verdict::Apart, "{}", pad[0]);
        }
        assert_eq!(told(&[wired(), bluetooth()], 2), Verdict::Apart);
        assert_eq!(told(&[wired(), bluetooth()], 1), Verdict::Apart, "one is not read yet");
    }

    #[test]
    fn a_pad_a_program_makes_counts_as_a_translation_also_beside_a_real_one() {
        assert_eq!(told(&[made()], 1), Verdict::MadeByAProgram);
        for real in [wired(), bluetooth(), wired_360()] {
            assert_eq!(told(&[real.clone(), made()], 2), Verdict::MadeByAProgram);
            assert_eq!(told(&[made(), real], 1), Verdict::MadeByAProgram, "whichever answers");
        }
    }

    #[test]
    fn a_playstation_pad_a_program_makes_keeps_them_all_out() {
        let shown = ids(&[r"HID\VID_054C&PID_05C4\2&1&0&0000", r"USB\VID_054C&PID_05C4\1&79&0&01", r"ROOT\SYSTEM\0001", r"HTREE\ROOT\0"]);
        assert_eq!(devices(&[bluetooth()], &[dualsense(), shown]), Devices::Made);
    }

    #[test]
    fn a_pad_without_a_device_counts_as_a_translation() {
        assert_eq!(told(&[], 1), Verdict::MorePadsThanDevices);
        assert_eq!(told(&[bluetooth()], 2), Verdict::MorePadsThanDevices);
        assert_eq!(judge(Devices::Hardware(1), 1, true, true), Verdict::SteamOverlay);
        assert_eq!(judge(Devices::Hardware(1), 1, false, false), Verdict::AnotherXInput);
        assert_eq!(judge(Devices::Unknown, 1, false, true), Verdict::NotKnownYet);
    }

    #[test]
    fn a_way_that_breaks_off_or_starts_at_a_playstation_pad_proves_nothing() {
        assert!(!on_hardware(&[]));
        assert!(!on_hardware(&ids(&[r"USB\VID_045E&PID_0B12\30", r"USB\ROOT_HUB30\7&32"])));
        assert!(!on_hardware(&ids(&[r"SWD\SYNTHETICGAMEPAD\0", r"ROOT\ACPI_HAL\0000", r"HTREE\ROOT\0"])));
        assert_eq!(told(&[on_pc(&[r"XUSB\0", r"USB\VID_054C&PID_0CE6\8&1d&0&7"])], 1), Verdict::MadeByAProgram, "a driver on the DualSense itself");
        assert!(on_hardware(&ids(&[r"USB\VID_045E&PID_0B12\30", r"acpi\qcom0000\0"])), "a PC without PCI");
    }

    #[test]
    fn the_systems_xinput_is_the_one_in_its_folder() {
        assert!(in_folder(r"C:\WINDOWS\SYSTEM32\XINPUT1_4.dll", r"C:\Windows\system32"));
        assert!(!in_folder(r"D:\Games\xinput1_4.dll", r"C:\Windows\system32"));
        assert!(!in_folder(r"C:\Windows\system32\other\xinput1_4.dll", r"C:\Windows\system32"));
        assert!(!in_folder("", r"C:\Windows\system32"));
        // A program that calls nothing of XInput does not load it.
        let _ = crate::xinput::now(0);
        assert!(system_xinput(), "this test's own");
    }

    #[test]
    fn another_xinput_is_the_systems_only_where_it_is_the_one_that_hands_on() {
        assert_eq!(fnv(b"a"), 0xaf63_dc4c_8601_ec8c, "the published value");
        assert!(!hands_on(b""));
        assert!(!hands_on(&vec![0; HANDS_ON.0 as usize]), "the length alone is not enough");
    }

    #[test]
    fn the_devices_of_this_pc_can_be_listed() {
        assert_ne!(look(), Devices::Unknown);
    }
}
