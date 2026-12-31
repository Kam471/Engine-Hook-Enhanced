//! Seam `mods/code`: loads the files that were checked, and stops by name when
//! one of them breaks the start or writes over a hook of ours.
//!
//! A library's start function runs inside `LoadLibraryExW`, on this thread and
//! under Windows' loader lock: it can hang, crash or say no. Each of the three
//! has an end of its own here.

use std::os::windows::ffi::OsStrExt as _;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use enginehook_contract::refusal::{Refusal, Value, line, stop_with};
use enginehook_seam::placed::Placed;
use windows_sys::Win32::Foundation::{
    ERROR_ACCESS_DENIED, ERROR_ACCESS_DISABLED_BY_POLICY, ERROR_BAD_EXE_FORMAT, ERROR_DLL_INIT_FAILED, ERROR_FILE_NOT_FOUND, ERROR_INVALID_IMAGE_HASH,
    ERROR_MOD_NOT_FOUND, ERROR_PROC_NOT_FOUND, ERROR_VIRUS_INFECTED, GetLastError,
};
use windows_sys::Win32::System::Diagnostics::Debug::{
    AddVectoredExceptionHandler, EXCEPTION_POINTERS, RemoveVectoredExceptionHandler, SEM_FAILCRITICALERRORS, SetThreadErrorMode,
};
use windows_sys::Win32::System::LibraryLoader::{LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW, SetDefaultDllDirectories};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};

use super::file::Held;

const SEAM: &str = "mods/code";
pub(crate) const HUNG: Refusal = Refusal::new("code-mod-start-hung");
pub(crate) const CRASHED: Refusal = Refusal::new("code-mod-start-crashed");
pub(crate) const OVER_HOOK: Refusal = Refusal::new("code-mod-over-hook");
const SEARCH: Refusal = Refusal::new("code-mod-search-not-set");
const NO_GUARD: Refusal = Refusal::new("code-mod-guard-not-started");

/// How long one file may take to start. A start function should do next to
/// nothing; the virus scanner's look at a new file is in this time too.
const START: Duration = Duration::from_secs(30);
/// Between two looks at our places while the game runs.
const LOOK: Duration = Duration::from_secs(1);

/// Loads the files that [`super::at_start`] kept, and says how many loaded.
/// Call once, with every place of ours written and before the title's first
/// instruction.
pub(crate) fn load() -> usize {
    let files = std::mem::take(&mut *super::PLAN.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
    if files.is_empty() { 0 } else { load_all(files, START) }
}

pub(super) fn load_all(files: Vec<Held>, limit: Duration) -> usize {
    // What the mods look for later, without a path, is not looked for in the
    // current folder or in PATH either. Our program's own folder stays: our
    // libraries lie there.
    // SAFETY: a flag, for the whole process.
    if unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_DEFAULT_DIRS) } == 0 {
        stop_with(SEAM, SEARCH, &[("error", Value::U(last_error().into()))]);
    }
    let mut ours = Placed::now();
    let guard = guard(limit);
    let mut loaded = Vec::new();
    for held in files {
        enginehook_loader::note_code_mod(&held.name);
        let answer = guarded(&guard, &held);
        check_ours(&mut ours, &held.name);
        match answer {
            Ok(()) => {
                tracing::warn!("mods: \"{}\" is loaded: code that is not EngineHook's runs in this game", held.name);
                loaded.push(held.name);
            }
            Err(failed) => match left_out(&failed) {
                Some(why) => tracing::warn!("mods: \"{}\" is not loaded: {why} (Windows error {})", held.name, failed.error),
                // It ran and broke: what it did before that stays done.
                None => stop_with(SEAM, CRASHED, &[("mod", Value::Show(&held.name)), ("error", Value::U(failed.error.into()))]),
            },
        }
    }
    drop(guard);
    if loaded.is_empty() {
        return 0;
    }
    println!("code mods      {} loaded", loaded.len());
    tracing::info!(places = ours.count(), "mods: the places of our hooks are looked at each second");
    let names = loaded.join(", ");
    let look = move || {
        let mut ours = ours;
        loop {
            std::thread::sleep(LOOK);
            check_ours(&mut ours, &names);
        }
    };
    if std::thread::Builder::new().name("code-mods-look".into()).spawn(look).is_err() {
        stop_with(SEAM, NO_GUARD, &[]);
    }
    loaded.len()
}

fn last_error() -> u32 {
    // SAFETY: no arguments.
    unsafe { GetLastError() }
}

fn over_hook(at: usize, mods: &str) -> ! {
    let place = enginehook_loader::locate(at);
    stop_with(SEAM, OVER_HOOK, &[("mods", Value::Show(&mods)), ("place", Value::Show(&place))])
}

/// Looks at the places of ours after foreign code ran; a code mod that took over
/// our prompt-icons seam owns the prompts, any other place ends the game.
fn check_ours(ours: &mut Placed, mods: &str) {
    let moved = ours.changed_places();
    if moved.is_empty() {
        return;
    }
    if let Some(change) = moved
        .iter()
        .find(|change| !enginehook_adapter::prompt_icons::is_site(change.place, change.at))
    {
        over_hook(change.at, mods);
    }
    enginehook_adapter::prompt_icons::hand_over();
    for change in &moved {
        ours.release(change.place);
    }
    tracing::warn!("mods: \"{mods}\" took over EngineHook's prompt icons; its prompt hooks are left to the mod");
}

thread_local! {
    /// This thread met an error of the processor's (an access violation, an
    /// illegal instruction) while it loaded a file.
    static BROKE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Windows answers a crash in a start function and one that says no with the
/// same error: this tells them apart. It only looks.
unsafe extern "system" fn see(info: *mut EXCEPTION_POINTERS) -> i32 {
    // SAFETY: Windows hands a whole record to a handler.
    let code = unsafe { (*(*info).ExceptionRecord).ExceptionCode }.cast_unsigned();
    // The system's own errors; a program's exceptions have the customer bit.
    if code & 0xF000_0000 == 0xC000_0000 {
        BROKE.set(true);
    }
    0
}

/// Loads one file while the guard counts.
fn guarded(guard: &Sender<Option<String>>, held: &Held) -> Result<(), Failed> {
    let path: Vec<u16> = held.path.as_os_str().encode_wide().chain([0]).collect();
    let tell = |what: Option<String>| {
        if guard.send(what).is_err() {
            stop_with(SEAM, NO_GUARD, &[]);
        }
    };
    tell(Some(held.name.clone()));
    let mut before = 0;
    // SAFETY: a zero-terminated full path of a file that is held open against
    // changes; the player allowed its code to run. Nothing of ours is locked.
    // The library stays for the life of the process.
    BROKE.set(false);
    let (library, error) = unsafe {
        let seer = AddVectoredExceptionHandler(1, Some(see));
        // A missing library is ours to say, not a window of Windows'.
        SetThreadErrorMode(SEM_FAILCRITICALERRORS, &mut before);
        let library = LoadLibraryExW(path.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
        let error = GetLastError();
        SetThreadErrorMode(before, std::ptr::null_mut());
        RemoveVectoredExceptionHandler(seer);
        (library, error)
    };
    tell(None);
    if library.is_null() { Err(Failed { error, broke: BROKE.get() }) } else { Ok(()) }
}

struct Failed {
    error: u32,
    broke: bool,
}

/// Why a file that did not load can simply be left out; `None`: it cannot.
fn left_out(failed: &Failed) -> Option<&'static str> {
    if failed.broke {
        return None;
    }
    Some(match failed.error {
        ERROR_MOD_NOT_FOUND | ERROR_FILE_NOT_FOUND => "it needs another library that Windows does not have. Only System32 is searched, and mods allowed before it by name",
        ERROR_PROC_NOT_FOUND => "it needs a function that a library of Windows does not have",
        ERROR_BAD_EXE_FORMAT => "it is damaged, or it needs a library that is not for 64-bit Windows",
        ERROR_DLL_INIT_FAILED => "its own start said no",
        ERROR_INVALID_IMAGE_HASH | ERROR_ACCESS_DISABLED_BY_POLICY | ERROR_ACCESS_DENIED => "Windows or a rule of this PC does not let it run",
        ERROR_VIRUS_INFECTED => "the virus scanner stopped it",
        _ => return None,
    })
}

/// A thread that ends the process when a file does not finish its start. It
/// has to run before the first load: a new thread would wait for the loader
/// lock that the hanging file holds. It is told each file's name, then `None`.
fn guard(limit: Duration) -> Sender<Option<String>> {
    let (tell, told) = channel();
    let (up, ready) = channel();
    let run = move || {
        let _ = up.send(());
        watch(&told, limit);
    };
    let started = std::thread::Builder::new().name("code-mods-guard".into()).spawn(run).is_ok();
    if !started || ready.recv().is_err() {
        stop_with(SEAM, NO_GUARD, &[]);
    }
    tell
}

fn watch(told: &Receiver<Option<String>>, limit: Duration) {
    while let Ok(what) = told.recv() {
        let Some(name) = what else { continue };
        if told.recv_timeout(limit) != Err(RecvTimeoutError::Timeout) {
            continue;
        }
        // Not an ordinary stop: its report asks Windows for the modules, and
        // that waits for the lock the file holds.
        let fields = [("mod", Value::Show(&name)), ("seconds", Value::U(limit.as_secs()))];
        enginehook_contract::sink::urgent_stop_line(&line(SEAM, HUNG, &fields, std::panic::Location::caller()));
        // SAFETY: this process, which cannot go on.
        unsafe { TerminateProcess(GetCurrentProcess(), 1) };
    }
}
