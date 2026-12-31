//! Our place in the title's own `libHttpClient.GDK.dll`: the function that
//! library calls for each web request, set through its public
//! `HCSetHttpCallPerformFunction` before the title initialises it. The rest of
//! the library stays the title's.
//!
//! Requests to the achievements service are answered on this PC; every other
//! one fails as it did before, with `cannot connect`.

use std::ffi::{CStr, c_char, c_void};
use std::sync::{Mutex, OnceLock};

use windows_sys::Win32::System::LibraryLoader::GetProcAddress;

use super::service::{Request, is_ours};
use crate::modules::xasync::{self, AsyncBlock};
use crate::modules::xgameruntime::{HRESULT, S_OK};

pub const DLL: &str = "libhttpclient.gdk.dll";
const E_FAIL: HRESULT = 0x8000_4005_u32 as i32;
/// `ERROR_WINHTTP_CANNOT_CONNECT`, as the library reports it without us.
const CANNOT_CONNECT: HRESULT = 0x8007_2EFD_u32 as i32;

type Call = *mut c_void;
type Perform = extern "system" fn(Call, *mut AsyncBlock, *mut c_void, *mut c_void);

/// The library's functions used here.
#[derive(Clone, Copy)]
struct Library {
    set_perform: extern "system" fn(Perform, *mut c_void) -> HRESULT,
    initialize: extern "system" fn(*mut c_void) -> HRESULT,
    url: extern "system" fn(Call, *mut *const c_char, *mut *const c_char) -> HRESULT,
    body: extern "system" fn(Call, *mut *const u8, *mut u32) -> HRESULT,
    set_status: extern "system" fn(Call, u32) -> HRESULT,
    set_header: extern "system" fn(Call, *const c_char, *const c_char) -> HRESULT,
    set_body: extern "system" fn(Call, *const u8, usize) -> HRESULT,
}

static LIBRARY: OnceLock<Library> = OnceLock::new();

/// The functions of the library mapped at `base`, or the name it does not have.
///
/// # Safety
/// `base` is a mapped `libHttpClient.GDK.dll`.
unsafe fn library(base: usize) -> Result<Library, &'static str> {
    macro_rules! export {
        ($name:literal) => {{
            // SAFETY: the caller's module; the type is that of the library's
            // public header, checked in its code.
            match unsafe { GetProcAddress(base as _, concat!($name, "\0").as_ptr()) } {
                Some(f) => unsafe { std::mem::transmute(f) },
                None => return Err($name),
            }
        }};
    }
    Ok(Library {
        set_perform: export!("HCSetHttpCallPerformFunction"),
        initialize: export!("HCInitialize"),
        url: export!("HCHttpCallRequestGetUrl"),
        body: export!("HCHttpCallRequestGetRequestBodyBytes"),
        set_status: export!("HCHttpCallResponseSetStatusCode"),
        set_header: export!("HCHttpCallResponseSetHeader"),
        set_body: export!("HCHttpCallResponseSetResponseBodyBytes"),
    })
}

/// The one function of the library answered here; its other exports stay the
/// title's own.
pub fn export(dll: &str, name: &str) -> Option<usize> {
    (dll.eq_ignore_ascii_case(DLL) && name == "HCInitialize").then_some(initialize as *const () as usize)
}

/// The title's `HCInitialize`: our function goes in first, then the library's
/// own answer. A library that does not take it is not initialised.
extern "system" fn initialize(args: *mut c_void) -> HRESULT {
    static SET: Mutex<bool> = Mutex::new(false);
    let mut set = SET.lock().unwrap_or_else(|e| e.into_inner());
    let library = match LIBRARY.get() {
        Some(library) => *library,
        None => {
            // SAFETY: the image published under this name is the title's library.
            let found = crate::runtime::image_named(DLL).ok_or("the library").and_then(|base| unsafe { library(base) });
            match found {
                Ok(library) => *LIBRARY.get_or_init(|| library),
                Err(missing) => {
                    tracing::error!(refusal = "achievements-http-library", missing, "achievements: the title's web library is not the known one: it is not started");
                    return E_FAIL;
                }
            }
        }
    };
    if !*set {
        let hr = (library.set_perform)(perform, std::ptr::null_mut());
        if hr < 0 {
            tracing::error!(refusal = "achievements-http-function", hr = format_args!("{hr:#010x}"), "achievements: the title's web library did not take our function");
            return hr;
        }
        *set = true;
    }
    (library.initialize)(args)
}

/// A call and its async block, both alive until the block completes.
struct Pending(Call, *mut AsyncBlock);
// SAFETY: the library keeps the call until the block completes, and lets one
// thread at a time write its answer: this one, before it completes the block.
unsafe impl Send for Pending {}

impl Pending {
    fn answer(self, library: &Library) {
        let Pending(call, block) = self;
        let hr = answered(library, call).err().unwrap_or(S_OK);
        if hr < 0 {
            tracing::error!(refusal = "achievements-http-answer", hr = format_args!("{hr:#010x}"), "achievements: the title's web library did not take an answer");
        }
        xasync::XAsyncComplete(block, hr, 0);
    }
}

fn answered(library: &Library, call: Call) -> Result<(), HRESULT> {
    let answer = super::answer(&request(library, call)?);
    let hr = [
        (library.set_status)(call, answer.status),
        (library.set_header)(call, c"Content-Type".as_ptr(), c"application/json; charset=utf-8".as_ptr()),
        (library.set_body)(call, answer.body.as_ptr(), answer.body.len()),
    ];
    hr.into_iter().find(|hr| *hr < 0).map_or(Ok(()), Err)
}

fn address(library: &Library, call: Call) -> Result<(String, String), HRESULT> {
    let (mut method, mut url) = (std::ptr::null(), std::ptr::null());
    let hr = (library.url)(call, &mut method, &mut url);
    if hr < 0 || method.is_null() || url.is_null() {
        return Err(if hr < 0 { hr } else { E_FAIL });
    }
    // SAFETY: strings of the call, which outlives this.
    let text = |p| unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    Ok((text(method), text(url)))
}

fn request(library: &Library, call: Call) -> Result<Request, HRESULT> {
    let (method, url) = address(library, call)?;
    let (mut bytes, mut size) = (std::ptr::null(), 0);
    let hr = (library.body)(call, &mut bytes, &mut size);
    if hr < 0 {
        return Err(hr);
    }
    // SAFETY: the call's own body, `size` bytes long.
    let body = if bytes.is_null() { Vec::new() } else { unsafe { std::slice::from_raw_parts(bytes, size as usize) }.to_vec() };
    Ok(Request { method, url, body })
}

/// The library's call for one web request, on the title's thread or a worker
/// of its queue. The library has begun `block`; whoever answers completes it.
extern "system" fn perform(call: Call, block: *mut AsyncBlock, _context: *mut c_void, _environment: *mut c_void) {
    let Some(library) = LIBRARY.get() else { return xasync::XAsyncComplete(block, E_FAIL, 0) };
    match address(library, call) {
        Ok((_, url)) if is_ours(&url) => {
            let pending = Pending(call, block);
            xasync::on_the_pool(move || pending.answer(library));
        }
        Ok((_, url)) => {
            offline(&url);
            xasync::XAsyncComplete(block, CANNOT_CONNECT, 0);
        }
        Err(hr) => xasync::XAsyncComplete(block, hr, 0),
    }
}

/// Says each host once.
fn offline(url: &str) {
    static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let host = url.split('/').nth(2).unwrap_or_default();
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    if !seen.iter().any(|h| h == host) {
        tracing::info!(host, "web request: offline");
        seen.push(host.to_owned());
    }
}
