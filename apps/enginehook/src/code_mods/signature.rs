//! What Windows says of a file's signature, for the launcher to show. It says
//! who signed the file, never that the file does no harm, and nothing is
//! decided from it. The file is read, not loaded; no network is used.

use std::os::windows::ffi::OsStrExt as _;
use std::os::windows::io::AsRawHandle as _;

use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::Security::Cryptography::{CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW};
use windows_sys::Win32::Security::WinTrust::{
    WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO, WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_FILE,
    WTD_DISABLE_MD2_MD4, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE, WTHelperGetProvCertFromChain,
    WTHelperGetProvSignerFromChain, WTHelperProvDataFromStateData, WinVerifyTrust,
};

use super::file::Held;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Signature {
    None,
    /// Whole, and by somebody Windows knows.
    Good(String),
    /// There is one, but the file is not the one that was signed, or Windows
    /// does not trust who signed.
    Bad,
}

// `winerror.h`: no signature, or a kind of file that has none.
const NO_SIGNATURE: [u32; 3] = [0x800B_0100, 0x800B_0003, 0x800B_0001];

pub(crate) fn of(held: &Held) -> Signature {
    let path: Vec<u16> = held.path.as_os_str().encode_wide().chain([0]).collect();
    let mut file = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: path.as_ptr(),
        hFile: held.open.as_raw_handle(),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_DISABLE_MD2_MD4,
        ..WINTRUST_DATA::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: the structures and the path live to the end of the block; the
    // state that the first call makes is read before the second one frees it.
    unsafe {
        let answer = WinVerifyTrust(INVALID_HANDLE_VALUE, &mut action, (&raw mut data).cast()).cast_unsigned();
        let signature = match answer {
            0 => Signature::Good(signer(&data)),
            code if NO_SIGNATURE.contains(&code) => Signature::None,
            _ => Signature::Bad,
        };
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(INVALID_HANDLE_VALUE, &mut action, (&raw mut data).cast());
        signature
    }
}

/// The name in the certificate of who signed; empty when it holds none.
///
/// # Safety
/// `data` holds the state of a check that was just made and is not closed.
unsafe fn signer(data: &WINTRUST_DATA) -> String {
    // SAFETY: each pointer is asked from the one before and looked at first.
    unsafe {
        let provider = WTHelperProvDataFromStateData(data.hWVTStateData);
        if provider.is_null() {
            return String::new();
        }
        let signer = WTHelperGetProvSignerFromChain(provider, 0, 0, 0);
        if signer.is_null() {
            return String::new();
        }
        let certificate = WTHelperGetProvCertFromChain(signer, 0);
        if certificate.is_null() || (*certificate).pCert.is_null() {
            return String::new();
        }
        let mut name = [0u16; 256];
        let len = CertGetNameStringW((*certificate).pCert, CERT_NAME_SIMPLE_DISPLAY_TYPE, 0, std::ptr::null(), name.as_mut_ptr(), name.len() as u32);
        String::from_utf16_lossy(&name[..(len as usize).saturating_sub(1)])
    }
}
