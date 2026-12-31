use std::panic::catch_unwind;

use super::*;

fn w(path: &str) -> Vec<u16> {
    path.encode_utf16().chain([0]).collect()
}

/// Named by the file alone, as the other tests of the process ask for files too.
fn known() {
    KNOWN.get_or_init(|| TakenOut {
        file: |path| String::from_utf16_lossy(path).ends_with("taken-out.rpf"),
        listed: |path| String::from_utf16_lossy(path).ends_with(r"taken-out\*"),
    });
}

fn stopped(run: impl FnOnce() + std::panic::UnwindSafe) -> String {
    let panic = catch_unwind(run).expect_err("a stop");
    panic.downcast_ref::<String>().cloned().unwrap_or_default()
}

#[test]
fn a_file_taken_out_is_there_and_another_is_not() {
    known();
    let dir = tempfile::tempdir().unwrap();
    let path = |name: &str| w(dir.path().join(name).to_str().unwrap());
    assert_eq!(GetFileAttributesW(path("taken-out.rpf").as_ptr()), FILE_ATTRIBUTE_ARCHIVE);
    assert_eq!(GetFileAttributesW(path("gone.rpf").as_ptr()), INVALID_FILE_ATTRIBUTES);
    // One that is in the folder is the host's to answer.
    std::fs::create_dir(dir.path().join("taken-out.rpf")).unwrap();
    assert_eq!(GetFileAttributesW(path("taken-out.rpf").as_ptr()) & 0x10, 0x10);
}

/// The calls themselves cannot unwind: what they do first is asked here.
#[test]
fn any_other_way_to_it_is_a_stop() {
    known();
    let by_path = |asked| move || failed::win32("CreateFileW", asked, || r"C:\game\taken-out.rpf".to_owned());
    for asked in [Asked::Open, Asked::Attributes] {
        let line = stopped(by_path(asked));
        assert!(line.contains(OTHERWISE.name()) && line.contains("CreateFileW"), "{line}");
    }
    by_path(Asked::Change)();
    failed::crt("fopen", Asked::Open, || r"C:\game\other.rpf".to_owned());
    let line = stopped(|| listing("FindFirstFileW", w(r"C:\taken-out\*").as_ptr()));
    assert!(line.contains(LISTED.name()), "{line}");
    listing("FindFirstFileW", w(r"C:\other\*").as_ptr());
}
