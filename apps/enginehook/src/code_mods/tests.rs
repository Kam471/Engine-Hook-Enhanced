use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::Duration;

use enginehook_host::layout::CODE_MODS;
use windows_sys::Win32::Security::Cryptography::CRYPTPROTECT_LOCAL_MACHINE;

use super::*;

/// The user's own key, as in the product. Windows opens it with what the user
/// logged on with, so a session without a password behind it (ssh with a key,
/// as on a build machine) is denied it: there the PC's key seals the list, and
/// all the rest is tested the same.
pub(super) fn whose_key() -> u32 {
    match consent::sealed_by_windows(b"a list", true, 0) {
        Err(why) if why.ends_with("(os error 5)") => CRYPTPROTECT_LOCAL_MACHINE,
        _ => 0,
    }
}

/// What the start function of a library made here does.
#[derive(Clone, Copy)]
pub(crate) enum Start {
    Fine,
    SaysNo,
    Crashes,
    Hangs,
    /// Writes one byte there.
    Writes(usize),
}

/// The smallest library Windows loads: headers and one page of code, with an
/// import by number from `needs`. `base`: where it wants to lie; it cannot be moved.
pub(crate) fn library(start: Start, base: u64, needs: Option<&str>) -> Vec<u8> {
    let mut b = vec![0u8; 0x400];
    let mut put = |at: usize, bytes: &[u8]| b[at..at + bytes.len()].copy_from_slice(bytes);
    put(0, b"MZ");
    put(0x3c, &0x40u32.to_le_bytes());
    put(0x40, b"PE\0\0");
    put(0x44, &0x8664u16.to_le_bytes());
    put(0x46, &1u16.to_le_bytes());
    put(0x54, &0xf0u16.to_le_bytes());
    // A program for large addresses, a library.
    put(0x56, &0x2022u16.to_le_bytes());
    let o = 0x58;
    put(o, &0x20bu16.to_le_bytes());
    put(o + 4, &0x200u32.to_le_bytes());
    put(o + 16, &0x1000u32.to_le_bytes());
    put(o + 20, &0x1000u32.to_le_bytes());
    put(o + 24, &base.to_le_bytes());
    put(o + 32, &0x1000u32.to_le_bytes());
    put(o + 36, &0x200u32.to_le_bytes());
    put(o + 40, &6u16.to_le_bytes());
    put(o + 48, &6u16.to_le_bytes());
    put(o + 56, &0x2000u32.to_le_bytes());
    put(o + 60, &0x200u32.to_le_bytes());
    put(o + 68, &2u16.to_le_bytes());
    // Data is not code.
    put(o + 70, &0x100u16.to_le_bytes());
    for (at, size) in [(72, 0x10_0000u64), (80, 0x1000), (88, 0x10_0000), (96, 0x1000)] {
        put(o + at, &size.to_le_bytes());
    }
    put(o + 108, &16u32.to_le_bytes());
    if needs.is_some() {
        put(o + 120, &0x1100u32.to_le_bytes());
        put(o + 124, &40u32.to_le_bytes());
    }
    let s = o + 0xf0;
    put(s, b".text");
    put(s + 8, &0x200u32.to_le_bytes());
    put(s + 12, &0x1000u32.to_le_bytes());
    put(s + 16, &0x200u32.to_le_bytes());
    put(s + 20, &0x200u32.to_le_bytes());
    put(s + 36, &0xE000_0020u32.to_le_bytes());
    let yes = [0xb8, 1, 0, 0, 0, 0xc3];
    let code = match start {
        Start::Fine => yes.to_vec(),
        Start::SaysNo => vec![0x31, 0xc0, 0xc3],
        // A write to address 0.
        Start::Crashes => vec![0x31, 0xc0, 0xc6, 0x00, 0x01, 0xc3],
        Start::Hangs => vec![0xeb, 0xfe],
        Start::Writes(at) => [&[0x48, 0xb8][..], &(at as u64).to_le_bytes(), &[0xc6, 0x00, 0x77], &yes].concat(),
    };
    put(0x200, &code);
    if let Some(needs) = needs {
        // One descriptor: the two tables of one number, and the name.
        for (at, value) in [(0, 0x1140u32), (12, 0x1180), (16, 0x1160)] {
            put(0x300 + at, &value.to_le_bytes());
        }
        for table in [0x340, 0x360] {
            put(table, &(1u64 << 63 | 1).to_le_bytes());
        }
        put(0x380, needs.as_bytes());
    }
    b
}

fn home() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let mods = dir.path().join(enginehook_mods::DIR);
    std::fs::create_dir(&mods).unwrap();
    (dir, mods)
}

fn why(answer: Result<Held, String>) -> String {
    match answer {
        Ok(held) => panic!("{} was taken", held.name),
        Err(why) => why,
    }
}

#[test]
fn nothing_is_loaded_until_both_answers_are_yes_and_only_the_same_file() {
    let _alone = PLAN_TEST.lock().unwrap_or_else(PoisonError::into_inner);
    let (dir, mods) = home();
    let data = dir.path();
    let file = mods.join("Trainer.asi");
    std::fs::write(&file, library(Start::Fine, 0x1_8000_0000, None)).unwrap();
    std::fs::write(mods.join("other.dll"), library(Start::Fine, 0x1_8100_0000, None)).unwrap();
    let start = |off| {
        let names = at_start(data, off);
        assert_eq!(PLAN.lock().unwrap().iter().map(|held| held.name.clone()).collect::<Vec<_>>(), names);
        forget();
        names
    };
    assert!(start(false).is_empty() && !data.join(CODE_MODS).exists(), "off as shipped");
    let mut consent = Consent::default();
    consent.on = true;
    consent.save(data).unwrap();
    assert!(start(false).is_empty(), "the switch alone loads nothing");
    let hash = file::hold(&mods, "Trainer.asi").unwrap().hash;
    consent.allow("Trainer.asi", &hash);
    consent.on = false;
    consent.save(data).unwrap();
    assert!(start(false).is_empty(), "the file alone neither");
    consent.on = true;
    consent.save(data).unwrap();
    assert_eq!(start(false), ["Trainer.asi"], "the other file was never seen");
    assert!(start(true).is_empty(), "a start without mods");
    // One byte more is another file; so is another file of the same name.
    std::fs::write(&file, [library(Start::Fine, 0x1_8000_0000, None), vec![0]].concat()).unwrap();
    assert!(start(false).is_empty());
    std::fs::write(&file, library(Start::Fine, 0x1_8000_0000, None)).unwrap();
    assert_eq!(start(false).len(), 1);
    std::fs::rename(&file, mods.join("renamed.asi")).unwrap();
    assert!(start(false).is_empty());
}

/// [`PLAN`] is the process's.
static PLAN_TEST: Mutex<()> = Mutex::new(());

#[test]
fn a_list_that_is_damaged_or_was_not_made_here_allows_nothing() {
    let (dir, _) = home();
    let data = dir.path();
    let path = data.join(CODE_MODS);
    assert_eq!(Consent::read(data), Ok(Consent::default()), "no list");
    let mut consent = Consent::default();
    consent.on = true;
    consent.allow("Name with spaces \u{e8}.asi", &"ab".repeat(32));
    consent.save(data).unwrap();
    assert_eq!(Consent::read(data).unwrap(), consent);
    assert!(consent.allows("NAME WITH SPACES \u{c8}.ASI", &"ab".repeat(32)));
    let sealed = std::fs::read(&path).unwrap();
    assert!(!sealed.windows(6).any(|w| w == b"spaces"), "it is sealed");
    let plain = format!("enginehook-code-mods 1\non 1\nfile {} a.asi\n", "ab".repeat(32));
    let mut turned = sealed.clone();
    *turned.last_mut().unwrap() ^= 1;
    for bad in [plain.as_bytes(), b"", &sealed[..sealed.len() / 2], &turned] {
        std::fs::write(&path, bad).unwrap();
        assert!(Consent::read(data).is_err(), "{} bytes", bad.len());
    }
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(Consent::read(data).is_err());
}

#[test]
fn a_file_is_held_against_every_change_until_it_is_let_go() {
    let (_dir, mods) = home();
    let path = mods.join("a.asi");
    std::fs::write(&path, library(Start::Fine, 0x1_8000_0000, None)).unwrap();
    let held = file::hold(&mods, "a.asi").unwrap();
    // Known from another tool's SHA-256 of the same bytes: 64 small letters.
    assert!(held.hash.len() == 64 && held.hash.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_lowercase()));
    assert!(held.path.is_absolute() && !held.path.to_str().unwrap().starts_with(r"\\"));
    assert!(std::fs::write(&path, b"other").is_err());
    assert!(std::fs::remove_file(&path).is_err());
    assert!(std::fs::rename(&path, mods.join("b.asi")).is_err());
    assert!(std::fs::rename(&mods, mods.with_extension("moved")).is_err(), "nor the folder above it");
    drop(held);
    // Somebody who can still write it could change it after the check.
    let writes = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
    assert!(why(file::hold(&mods, "a.asi")).contains("another program"));
    drop(writes);
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn links_other_places_and_files_that_are_no_libraries_are_refused() {
    let (dir, mods) = home();
    let good = library(Start::Fine, 0x1_8000_0000, None);
    let outside = dir.path().join("outside.dll");
    std::fs::write(&outside, &good).unwrap();
    for name in ["../outside.dll", r"..\outside.dll", "C:outside.dll", "a.asi:b.dll", "a.exe", "readme.txt"] {
        assert!(why(file::hold(&mods, name)).contains("not a .dll or .asi file of the mods folder"), "{name}");
    }
    let hidden = "photo\u{202e}gnp.dll";
    std::fs::write(mods.join(hidden), &good).unwrap();
    assert!(why(file::hold(&mods, hidden)).contains("hidden characters"));
    // Without the right to make links there is none to refuse.
    if std::os::windows::fs::symlink_file(&outside, mods.join("link.dll")).is_ok() {
        assert!(why(file::hold(&mods, "link.dll")).contains("a link"));
        assert!(list(&mods).contains(&"link.dll".to_owned()), "the page says why");
    } else {
        eprintln!("not checked: this account makes no links");
    }
    std::fs::create_dir(mods.join("folder.dll")).unwrap();
    assert!(!list(&mods).contains(&"folder.dll".to_owned()));
    let mut x86 = good.clone();
    x86[0x44..0x46].copy_from_slice(&0x14cu16.to_le_bytes());
    let mut program = good.clone();
    program[0x57] = 0;
    let mut far = good.clone();
    far[0x3c..0x40].copy_from_slice(&[0xff; 4]);
    for bad in [&b"code"[..], b"", b"MZ", &x86, &program, &far, &good[..0x50]] {
        std::fs::write(mods.join("bad.dll"), bad).unwrap();
        assert!(why(file::hold(&mods, "bad.dll")).contains("64-bit"));
    }
}

#[test]
fn a_hash_is_the_sha256_everybody_knows() {
    let (_dir, mods) = home();
    let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join(r"System32\version.dll");
    std::fs::copy(&system, mods.join("a.dll")).unwrap();
    let held = file::hold(&mods, "a.dll").unwrap();
    let theirs = Command::new("certutil").arg("-hashfile").arg(&system).arg("SHA256").output().unwrap();
    assert!(String::from_utf8_lossy(&theirs.stdout).replace(' ', "").contains(&held.hash));
}

#[test]
fn the_signature_is_what_windows_says() {
    let (_dir, mods) = home();
    std::fs::write(mods.join("a.dll"), library(Start::Fine, 0x1_8000_0000, None)).unwrap();
    assert_eq!(signature::of(&file::hold(&mods, "a.dll").unwrap()), signature::Signature::None);
    // A file with a signature inside, which most of System32 has not.
    let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
    let signed = ["ntdll.dll", "kernel32.dll", "msvcp140.dll", "vcruntime140.dll"].iter().find_map(|name| {
        std::fs::copy(system.join(name), mods.join(name)).ok()?;
        let held = file::hold(&mods, name).ok()?;
        matches!(signature::of(&held), signature::Signature::Good(_)).then_some((*name, held))
    });
    let Some((name, held)) = signed else { return eprintln!("not checked: no signed file at hand") };
    assert!(matches!(signature::of(&held), signature::Signature::Good(who) if who.contains("Microsoft")));
    drop(held);
    // One byte of its code turned: the signature is not this file's.
    let mut bytes = std::fs::read(mods.join(name)).unwrap();
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    std::fs::write(mods.join(name), bytes).unwrap();
    assert_eq!(signature::of(&file::hold(&mods, name).unwrap()), signature::Signature::Bad);
}

// The loads are real, each in a process of its own: a library cannot be taken
// out again, and some of these end the process.

/// In the folder a child starts in: without it the child's test has nothing to do.
const CHILD: &str = "child-of-the-loads";

fn is_loaded(name: &str) -> bool {
    let name: Vec<u16> = name.encode_utf16().chain([0]).collect();
    // SAFETY: a zero-terminated name.
    !unsafe { windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(name.as_ptr()) }.is_null()
}

/// The child: loads all of the folder as a start would after two answers.
#[test]
fn child_of_the_loads() {
    let here = std::env::current_dir().unwrap();
    if !here.join(CHILD).is_file() {
        return;
    }
    let mods = here.join(enginehook_mods::DIR);
    // A place of ours that a mod may write over.
    let page = 0x2_0000_0000usize as *const std::ffi::c_void;
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc};
    // SAFETY: a fresh page at a fixed place, kept to the end of the process.
    assert_eq!(unsafe { VirtualAlloc(page, 0x1000, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) }.cast_const(), page);
    enginehook_seam::placed::note(page as usize + 0x10, 5);
    let files = list(&mods).iter().map(|name| file::hold(&mods, name).unwrap()).collect();
    super::load::load_all(files, Duration::from_secs(2));
    for name in list(&mods) {
        println!("module {name} {}", is_loaded(&name));
    }
    println!("went on");
}

/// Runs the child on a folder with `files`, from a folder that holds `planted`.
fn loads(files: &[(&str, Vec<u8>)], planted: Option<(&str, Vec<u8>)>) -> (Output, String) {
    let (dir, mods) = home();
    std::fs::write(dir.path().join(CHILD), b"").unwrap();
    for (name, bytes) in files {
        std::fs::write(mods.join(name), bytes).unwrap();
    }
    if let Some((name, bytes)) = planted {
        std::fs::write(dir.path().join(name), bytes).unwrap();
    }
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "code_mods::tests::child_of_the_loads", "--nocapture"])
        .env("PATH", dir.path())
        .current_dir(dir.path())
        .output()
        .unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    (out, said)
}

#[test]
fn what_was_allowed_is_loaded_and_one_that_says_no_is_left_out() {
    let (out, said) = loads(&[("a.asi", library(Start::SaysNo, 0x1_8000_0000, None)), ("b.dll", library(Start::Fine, 0x1_8100_0000, None))], None);
    assert!(out.status.success(), "{said}");
    assert!(said.contains("module a.asi false") && said.contains("module b.dll true") && said.contains("went on"), "{said}");
}

#[test]
fn a_library_a_mod_needs_is_not_looked_for_beside_it_nor_in_the_current_folder_nor_in_path() {
    let helper = library(Start::Fine, 0x1_8200_0000, None);
    let needs = library(Start::Fine, 0x1_8000_0000, Some("planted-helper.dll"));
    // The same file with a library of System32 in its place loads.
    let (_, said) = loads(&[("a.asi", library(Start::Fine, 0x1_8000_0000, Some("version.dll")))], None);
    assert!(said.contains("module a.asi true"), "{said}");
    // Beside the mod under the name it asks for, but after it in the order:
    // looked for, it would be found there.
    let files = [("a.asi", needs), ("planted-helper.dll", helper.clone())];
    let (out, said) = loads(&files, Some(("planted-helper.dll", helper)));
    assert!(out.status.success(), "{said}");
    assert!(said.contains("module a.asi false") && said.contains("went on"), "{said}");
}

#[test]
fn a_crash_or_a_hang_at_the_start_and_a_write_over_a_hook_end_by_name() {
    let one = |start| loads(&[("bad mod.asi", library(start, 0x1_8000_0000, None))], None);
    for (start, refusal) in [(Start::Crashes, CRASHED), (Start::Hangs, HUNG), (Start::Writes(0x2_0000_0012), OVER_HOOK)] {
        let (out, said) = one(start);
        assert!(!out.status.success() && !said.contains("went on"), "{refusal}: {said}");
        assert!(said.contains(&format!("STRICT STOP seam=mods/code refusal={refusal}")) && said.contains("bad mod.asi"), "{refusal}: {said}");
    }
    // Beside our place is the mod's own affair.
    let (out, said) = one(Start::Writes(0x2_0000_0020));
    assert!(out.status.success() && said.contains("went on"), "{said}");
}
