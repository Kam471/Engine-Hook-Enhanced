use enginehook_contract::refusal::Refusal;
use enginehook_seam::sitetable::{ImageIdentity, SiteTable};

use super::install::{decode, install_table};
use super::*;

const TABLE: &str = include_str!("../../sites/achievement-origin.toml");

fn table() -> SiteTable {
    SiteTable::parse(TABLE).expect("the row parses")
}

#[test]
fn the_row_is_the_evaluation_and_others_are_refused() {
    let name = |refused: Result<(), Refusal>| refused.unwrap_err().name();
    let good = table();
    assert!(good.verify_sites().is_empty());
    assert_eq!(decode(&good.sites[0]).unwrap().rva, 0x2f1_7b2f);
    let other = ImageIdentity { blake3: "0".repeat(64), ..good.image.clone() };
    assert_eq!(name(install_table(&good, 0, &other)), "achievement-origin-image-mismatch");
    let mut none = table();
    none.sites.clear();
    assert_eq!(name(install_table(&none, 0, &good.image)), "achievement-origin-site-row");
    for edit in [
        |t: &mut SiteTable| t.sites[0].name = "report".into(),
        |t: &mut SiteTable| t.sites[0].bytes[2] = 0x23,
        |t: &mut SiteTable| t.sites[0].seam = "policy/other".into(),
    ] {
        let mut changed = table();
        edit(&mut changed);
        assert_eq!(name(install_table(&changed, 0, &good.image)), "achievement-origin-site-row");
    }
}

/// The stub, run over a made-up tracker: `mov rdi, rcx` before it, and after
/// it what the title's function would have left.
#[test]
fn the_stub_keeps_the_flag_and_does_what_the_title_does() {
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree};
    let row = table();
    let kept = [const { AtomicU8::new(7) }; ROWS];
    // SAFETY: a page of ours.
    let page = unsafe { VirtualAlloc(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) }.cast::<u8>();
    assert!(!page.is_null());
    const END: usize = 256;
    // push rdi; push rbx; mov rdi, rcx
    let mut code = vec![0x57, 0x53, 0x48, 0x89, 0xCF];
    code.extend(stub(kept.as_ptr() as usize, &row.sites[0].bytes, page as usize + END));
    assert!(code.len() <= END);
    // lea rax, [rsp+28h]; sub rax, rbx (0: rbx is that address); pop rbx; pop rdi; ret
    let end = [0x48, 0x8D, 0x44, 0x24, 0x28, 0x48, 0x29, 0xD8, 0x5B, 0x5F, 0xC3];
    // SAFETY: both fit in the page.
    unsafe {
        page.copy_from_nonoverlapping(code.as_ptr(), code.len());
        page.add(END).copy_from_nonoverlapping(end.as_ptr(), end.len());
    }
    // SAFETY: the code just written; it reads and writes the tracker given and `kept`.
    let run: unsafe extern "system" fn(*mut u8) -> usize = unsafe { std::mem::transmute(page) };
    let evaluate = |id: i32, flag: u8| {
        let mut tracker = [0xAAu8; 0x40];
        tracker[0x14..0x18].copy_from_slice(&id.to_le_bytes());
        tracker[0x22] = flag;
        let mut after = tracker;
        after[0x22] = 0;
        // SAFETY: a tracker as large as the title's fields read here.
        assert_eq!(unsafe { run(tracker.as_mut_ptr()) }, 0, "the local's address");
        assert_eq!(tracker, after, "the flag is cleared, nothing else changes");
    };
    evaluate(13, 1);
    evaluate(54, 0);
    assert!(first(&kept, 13) && !first(&kept, 54));
    evaluate(13, 0);
    assert!(!first(&kept, 13), "the last evaluation counts");
    let before: Vec<u8> = kept.iter().map(|k| k.load(Relaxed)).collect();
    evaluate(64, 1);
    evaluate(-1, 1);
    assert_eq!(kept.iter().map(|k| k.load(Relaxed)).collect::<Vec<_>>(), before, "no such achievement");
    assert!(!first(&kept, 64) && !first(&kept, u32::MAX));
    // SAFETY: the page above, no longer used.
    unsafe { VirtualFree(page.cast(), 0, MEM_RELEASE) };
}
