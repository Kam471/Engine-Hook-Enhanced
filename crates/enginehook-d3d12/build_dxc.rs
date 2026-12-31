//! The pinned shader compiler `dxc.exe`: where it is and how it is run. Shared
//! by `build.rs`, for the backend's own shaders, and by the tests that compile
//! a small program of their own.

#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// The pinned compiler for the tests (the build script knows its folder):
/// `vendor/dxc/pkg` of the repository, or of the workspace above it
/// (`build_vendor.rs`), whose `dxc.exe` loads the `dxcompiler.dll` and the signing `dxil.dll` of its own
/// folder. `None` when it is not there: the caller fails by name, never
/// with another compiler.
pub fn find_dxc() -> Option<PathBuf> {
    let relative = "vendor/dxc/pkg/build/native/bin/x64/dxc.exe";
    let dxc = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().skip(1).map(|root| root.join(relative)).find(|path| path.exists())?;
    let folder = dxc.parent()?;
    (dxc.exists() && folder.join("dxcompiler.dll").exists() && folder.join("dxil.dll").exists()).then_some(dxc)
}

/// `dxc.exe` is a Windows program: on Linux Wine runs it.
pub fn dxc_command(dxc: &Path) -> std::process::Command {
    if cfg!(windows) {
        return std::process::Command::new(dxc);
    }
    let mut wine = std::process::Command::new("wine");
    wine.arg(dxc);
    wine
}

pub fn cannot_run(dxc: &Path, error: &std::io::Error) -> String {
    let help = if cfg!(windows) { "" } else { ". It is a Windows program: install Wine, so that the command `wine` runs it" };
    format!("shader compiler: cannot run {}: {error}{help}", dxc.display())
}

/// Compiles the entry `main` of `source` for `profile` (`cs_6_6`) to signed DXIL
/// at `out`, without debug, reflection and root signature parts: what a test
/// takes for a translated stage.
pub fn compile(dxc: &Path, source: &Path, profile: &str, out: &Path) -> Result<Vec<u8>, String> {
    let run = dxc_command(dxc)
        .args(["-T", profile, "-E", "main", "-HV", "2021", "-O3", "-Qstrip_debug", "-Qstrip_reflect"])
        .args(["-Qstrip_rootsignature", "-Fo"])
        .arg(out)
        .arg(source)
        .output()
        .map_err(|e| cannot_run(dxc, &e))?;
    if !run.status.success() {
        return Err(format!(
            "test-shader-compile: {} failed:\n{}{}",
            source.display(),
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        ));
    }
    std::fs::read(out).map_err(|e| format!("test-shader-compile: {}: {e}", out.display()))
}
