use std::ffi::{CStr, CString, c_char, c_void};

use enginehook_loader::{ImportResolver as _, Resolution, UnimplementedPolicy};
use enginehook_pe::ImportSymbol;

use super::super::client::DLL;
use super::super::store::read;
use super::{NUMBERS, Request, TITLE, list, one};
use crate::modules::xasync::{AsyncBlock, XAsyncGetStatus, XTaskQueueCreate};
use crate::{HleResolver, HostPolicy};

fn named(name: &str) -> ImportSymbol {
    ImportSymbol::Name { hint: 0, name: name.into() }
}

#[test]
fn only_the_start_of_the_titles_library_is_answered_here() {
    let resolver = HleResolver::new(HostPolicy::default());
    assert!(matches!(resolver.resolve("libHttpClient.GDK.dll", &named("HCInitialize")), Resolution::Found { .. }));
    for name in ["HCCleanup", "HCHttpCallCreate", "HCSetHttpCallPerformFunction"] {
        assert_eq!(resolver.resolve(DLL, &named(name)), Resolution::Missing, "{name}");
    }
    assert!(!crate::registry().iter().any(|m| m.serves(DLL)), "the title's own file is still loaded");
}

/// The whole way through the title's own library, without the title: its
/// request, our answer, what the library then holds.
///
/// `ENGINEHOOK_GAME_DIR=<the game's folder> cargo test -p enginehook-hle --lib achievements -- --ignored`
#[test]
#[ignore = "needs libHttpClient.GDK.dll of the game's folder, named by ENGINEHOOK_GAME_DIR"]
fn the_titles_library_brings_our_answers() {
    let game = enginehook_host::config::Config::load().unwrap().game();
    let dir = tempfile::tempdir().unwrap();
    let images = enginehook_loader::load_title_dll(DLL, &game, dir.path(), &|name| name.eq_ignore_ascii_case(DLL)).unwrap();
    let [(_, image)] = &images[..] else { panic!("one image") };
    crate::runtime::set_image_path(image.base(), &game.join(DLL));
    let resolver = HleResolver::new(HostPolicy::default());
    image.bind_imports(&resolver, UnimplementedPolicy::Trap).unwrap();
    // SAFETY: bound just now, by the thread that goes on using it.
    unsafe { image.attach() }.unwrap();

    macro_rules! f {
        ($name:literal, $($arg:ty),*) => {{
            // SAFETY: the types of the library's public header.
            let f: extern "system" fn($($arg),*) -> i32 = unsafe { std::mem::transmute(image.export($name).expect($name)) };
            f
        }};
    }
    type Call = *mut c_void;
    let create = f!("HCHttpCallCreate", *mut Call);
    let set_url = f!("HCHttpCallRequestSetUrl", Call, *const c_char, *const c_char);
    let set_body = f!("HCHttpCallRequestSetRequestBodyString", Call, *const c_char);
    let start = f!("HCHttpCallPerformAsync", Call, *mut AsyncBlock);
    let status_of = f!("HCHttpCallResponseGetStatusCode", Call, *mut u32);
    let error_of = f!("HCHttpCallResponseGetNetworkErrorCode", Call, *mut i32, *mut u32);
    let body_of = f!("HCHttpCallResponseGetResponseString", Call, *mut *const c_char);

    const THREAD_POOL: u32 = 1;
    let mut queue = std::ptr::null();
    assert_eq!(XTaskQueueCreate(THREAD_POOL, THREAD_POOL, &mut queue), 0);
    let ask = |request: &Request| {
        let mut call = std::ptr::null_mut();
        assert_eq!(create(&mut call), 0);
        let (method, url) = (CString::new(request.method.as_str()).unwrap(), CString::new(request.url.as_str()).unwrap());
        assert_eq!(set_url(call, method.as_ptr(), url.as_ptr()), 0);
        if !request.body.is_empty() {
            assert_eq!(set_body(call, CString::new(request.body.clone()).unwrap().as_ptr()), 0);
        }
        let mut block = AsyncBlock { queue, context: std::ptr::null_mut(), callback: None, internal: [0; 4] };
        assert_eq!(start(call, &mut block), 0);
        let done = XAsyncGetStatus(&mut block, true);
        let (mut status, mut hr, mut error, mut body) = (0, 0, 0, std::ptr::null());
        assert_eq!((status_of(call, &mut status), error_of(call, &mut hr, &mut error), body_of(call, &mut body)), (0, 0, 0));
        // SAFETY: a string of the call, which is never closed here.
        let body = if body.is_null() { String::new() } else { unsafe { CStr::from_ptr(body) }.to_str().unwrap().to_owned() };
        (done, status, hr, body)
    };

    let path = enginehook_host::layout::achievements(dir.path());
    std::fs::create_dir(path.parent().unwrap()).unwrap();
    super::super::keep_in(dir.path(), TITLE, NUMBERS);
    let Resolution::Found { address, .. } = resolver.resolve(DLL, &named("HCInitialize")) else { panic!("ours") };
    // SAFETY: the library's public type.
    let initialize: extern "system" fn(*mut c_void) -> i32 = unsafe { std::mem::transmute(address) };
    assert_eq!(initialize(std::ptr::null_mut()), 0);

    let all = list(&format!("titleId={TITLE}&maxItems=55"));
    let (done, status, hr, body) = ask(&all);
    assert_eq!((done, status, hr), (0, 200, 0), "{body}");
    assert!(body.starts_with(r#"{"achievements":[]"#), "{body}");
    assert_eq!(ask(&one("7", "100")).1, 200);
    assert_eq!(ask(&one("99", "100")).1, 400);
    assert!(ask(&all).3.contains(r#""id":"7""#));
    assert_eq!(read(&path, Some(TITLE), NUMBERS).unwrap().entries[&7].percent, 100);
    let away = Request { method: "GET".into(), url: "https://example.invalid/x".into(), body: Vec::new() };
    // As the library itself fails where this host refuses its connection.
    assert_eq!(ask(&away), (0x8007_2EFD_u32 as i32, 0, 0, String::new()));
}
