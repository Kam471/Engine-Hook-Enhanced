//! The files of others that an option needs. NVIDIA's and the frame makers' are not
//! part of this program, and AMD's may have been lost: each is got from its
//! maker's own GitHub by `get-files.ps1`, which keeps only the very files this was
//! tested with. The same ones as `GET-FILES.cmd` brings, into the same folders.
//!
//! It happens in the launcher alone, before the option is taken or the game
//! starts ([`super::page_download`] shows it), never while the game runs.
//!
//! From EngineHook Revamped 0.1.4 (Volteone and contributors, GPL-3.0-or-later),
//! there after Darner's sdk_offer.rs (GPL-3.0-or-later).

use std::io::{BufRead, BufReader};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;

use enginehook_d3d12::streamline;
use enginehook_d3d12::upscale::ffx;
use enginehook_settings::model::{Field, Settings, Upscaler};
use enginehook_settings::nvidia::{FrameGeneration, FrameMaker, RayReconstruction};

use super::session::Kind;

const SCRIPT: &str = include_str!("../../scripts/get-files.ps1");
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Maker {
    Nvidia,
    XeMfg,
    Sm86,
    Amd,
}

impl Maker {
    /// Its name for the script.
    fn key(self) -> &'static str {
        match self {
            Maker::Nvidia => "nvidia",
            Maker::XeMfg => "xemfg",
            Maker::Sm86 => "sm86",
            Maker::Amd => "amd",
        }
    }

    /// The files nothing of it works without, in [`Maker::home`].
    fn files(self) -> &'static [&'static str] {
        match self {
            Maker::Nvidia => &["sl.interposer.dll", "sl.common.dll", "sl.dlss.dll", "sl.dlss_d.dll", "sl.dlss_g.dll", "sl.reflex.dll", "sl.pcl.dll", "nvngx_dlss.dll", "nvngx_dlssd.dll", "nvngx_dlssg.dll"],
            Maker::XeMfg => &["mfg/MFGUnlocker.dll", "mfg/RTXMFG-XeSS/libxess_fg.dll", "mfg/RTXMFG-XeSS/libxell.dll"],
            Maker::Sm86 => &["helper/version.dll", "helper/dlssg_sm86.ini", "helper/dlssg_sm86/backend/sm86_backend.dll"],
            Maker::Amd => &[ffx::LOADER_DLL, ffx::UPSCALER_DLL],
        }
    }

    /// The folder its files go to, for a program in `program`.
    fn home(self, program: &Path) -> PathBuf {
        if self == Maker::Amd { program.to_path_buf() } else { program.join(streamline::FOLDER) }
    }
}

fn program() -> Option<PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.to_path_buf())
}

/// Whose files `next` needs and the disk does not have. `now`: the settings it
/// follows, when the player changes something.
pub(super) fn needed(now: Option<&Settings>, next: &Settings) -> Vec<Maker> {
    program().map(|program| lacking(now, next, &program)).unwrap_or_default()
}

fn lacking(now: Option<&Settings>, next: &Settings, program: &Path) -> Vec<Maker> {
    let undecided = next.undecided.has(Field::Upscaler);
    let frames = next.frame_generation != FrameGeneration::Off;
    let nvidias = next.upscaler == Upscaler::Dlss && !undecided || frames || next.ray_reconstruction != RayReconstruction::Off || next.max_ray_tracing;
    // SM86 is the value every file begins with, and NVIDIA's own makes the frames
    // without it: it is got where the player takes it from another one.
    let sm86 = next.frame_maker == FrameMaker::Sm86 && now.is_some_and(|now| now.frame_maker != FrameMaker::Sm86);
    // (A first start asks AMD's what the card can do. A folder of the player's
    // own is not ours to fill.)
    let fsr4 = (next.upscaler == Upscaler::Temporal || undecided) && next.fsr4_dll_dir.is_empty();
    // (What is not of NVIDIA's here is of no use without its files.)
    let wants = [
        (Maker::Nvidia, enginehook_d3d12::gpu_build::is_nvidia() && nvidias),
        (Maker::XeMfg, enginehook_d3d12::gpu_build::is_nvidia() && frames && next.frame_maker == FrameMaker::XeMfg),
        (Maker::Sm86, enginehook_d3d12::gpu_build::is_nvidia() && sm86),
        (Maker::Amd, fsr4),
    ];
    let lacks = |maker: Maker| {
        let home = maker.home(program);
        maker.files().iter().any(|file| !home.join(file).is_file())
    };
    wants.into_iter().filter(|&(maker, wanted)| wanted && lacks(maker)).map(|(maker, _)| maker).collect()
}

/// What follows once the files are here.
pub(super) enum Then {
    Start(Kind),
    /// These settings are taken.
    Take(Box<Settings>),
}

/// The file that comes now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct At {
    pub name: String,
    pub number: u32,
    pub of: u32,
    pub done: u64,
    pub total: u64,
}

/// A line of the script's.
#[derive(Debug, PartialEq, Eq)]
enum Line {
    File(At),
    Here(u64),
    Error(String),
}

fn line(text: &str) -> Option<Line> {
    let (kind, rest) = text.trim().split_once(' ')?;
    match kind {
        "@file" => {
            let mut parts = rest.splitn(4, ' ');
            let mut number = || parts.next()?.parse::<u64>().ok();
            let (at, of, total) = (number()?, number()?, number()?);
            Some(Line::File(At { name: parts.next()?.to_owned(), number: at as u32, of: of as u32, done: 0, total }))
        }
        "@at" => rest.parse().ok().map(Line::Here),
        "@error" => Some(Line::Error(rest.to_owned())),
        _ => None,
    }
}

#[derive(Default)]
struct Shared {
    /// So many makers are done.
    done: usize,
    at: Option<At>,
    failure: Option<String>,
    /// The script that runs, to end it.
    child: Option<Child>,
    stopped: bool,
}

type Slot = Arc<Mutex<Shared>>;

/// The thread that gets them, and what it says. Dropping it ends it now, and
/// waits until nothing of it is left: a file that has not all come has no name
/// yet and is taken away.
#[derive(Default)]
struct Work {
    slot: Slot,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Work {
    fn drop(&mut self) {
        {
            let mut shared = held(&self.slot);
            shared.stopped = true;
            if let Some(child) = &mut shared.child {
                let _ = child.kill();
            }
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn held(slot: &Slot) -> std::sync::MutexGuard<'_, Shared> {
    slot.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The files of some makers, one after the other.
pub(super) struct Download {
    pub makers: Vec<Maker>,
    pub then: Then,
    begun: bool,
    work: Work,
}

impl Download {
    pub fn new(makers: Vec<Maker>, then: Then) -> Download {
        Download { makers, then, begun: false, work: Work::default() }
    }

    /// Whether [`Download::begin`] is due.
    pub fn waits(&self) -> bool {
        !self.begun
    }

    /// Whether the game starts after it.
    pub fn starts(&self) -> bool {
        matches!(self.then, Then::Start(_))
    }

    pub fn done(&self) -> usize {
        held(&self.work.slot).done
    }

    pub fn at(&self) -> Option<At> {
        held(&self.work.slot).at.clone()
    }

    pub fn failure(&self) -> Option<String> {
        held(&self.work.slot).failure.clone()
    }

    pub fn all_here(&self) -> bool {
        self.done() == self.makers.len()
    }

    /// Gets them on a thread of its own; `news` is called there when there is
    /// something to see.
    pub fn begin(&mut self, news: impl Fn() + Send + 'static) {
        self.begun = true;
        let (slot, makers) = (self.work.slot.clone(), self.makers.clone());
        let from = self.done();
        let spawned = std::thread::Builder::new().name("launcher-download".into()).spawn(move || {
            for &maker in &makers[from..] {
                let went = fetch(maker, &slot, &news);
                let mut shared = held(&slot);
                if shared.stopped {
                    return;
                }
                shared.at = None;
                match went {
                    Ok(()) => shared.done += 1,
                    Err(why) => shared.failure = Some(why),
                }
                let failed = shared.failure.is_some();
                drop(shared);
                news();
                if failed {
                    return;
                }
            }
        });
        match spawned {
            Ok(thread) => self.work.thread = Some(thread),
            Err(e) => held(&self.work.slot).failure = Some(e.to_string()),
        }
    }

    /// Once more after a failure; what is here stays.
    pub fn again(&mut self) {
        if held(&self.work.slot).failure.take().is_some() {
            self.begun = false;
        }
    }

    #[cfg(test)]
    pub fn for_test(makers: Vec<Maker>, then: Then, done: usize, at: Option<At>, failure: Option<&str>) -> Download {
        let shared = Shared { done, at, failure: failure.map(str::to_owned), ..Shared::default() };
        Download { makers, then, begun: true, work: Work { slot: Arc::new(Mutex::new(shared)), thread: None } }
    }
}

/// For a start without the launcher: the same, with a line for each file.
pub(super) fn fetch_in_console(maker: Maker) -> Result<(), String> {
    let slot = Slot::default();
    let shown = Mutex::new(0);
    let of = slot.clone();
    fetch(maker, &slot, &move || {
        let Some(at) = held(&of).at.clone() else { return };
        let mut shown = shown.lock().unwrap_or_else(PoisonError::into_inner);
        if std::mem::replace(&mut *shown, at.number) != at.number {
            println!("  {} ({} of {}, {} MB)", at.name, at.number, at.of, at.total.div_ceil(1 << 20));
        }
    })
}

/// Runs the script for `maker` and keeps what it says in `slot`.
fn fetch(maker: Maker, slot: &Slot, news: &dyn Fn()) -> Result<(), String> {
    let program = program().ok_or("the program has no folder")?;
    let to = maker.home(&program);
    let place = |e: std::io::Error| format!("nothing can be written to {}: {e}", to.display());
    std::fs::create_dir_all(&to).map_err(place)?;
    let script = to.join("get-files.ps1");
    std::fs::write(&script, SCRIPT).map_err(place)?;
    let went = run(maker, &script, &to, slot, news);
    let _ = std::fs::remove_file(&script);
    if went.is_err() {
        leave_nothing(&to);
    }
    went?;
    match maker.files().iter().map(|file| to.join(file)).find(|file| !file.is_file()) {
        Some(file) => Err(format!("{} was taken away again; look into your virus scanner", file.display())),
        None => Ok(()),
    }
}

/// Takes away what an ended script had half of.
fn leave_nothing(home: &Path) {
    let mut folders = vec![home.to_path_buf()];
    folders.extend(["mfg", "mfg/RTXMFG-XeSS", "helper"].map(|folder| home.join(folder)));
    folders.extend(["", "backend", "kernels", "rr", "runtime", "sr", "xefg"].map(|folder| home.join("helper/dlssg_sm86").join(folder)));
    for folder in folders {
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if [".dll.part", ".txt.part", ".ini.part", ".md.part"].iter().any(|end| name.ends_with(end)) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

fn run(maker: Maker, script: &Path, to: &Path, slot: &Slot, news: &dyn Fn()) -> Result<(), String> {
    // Without PowerShell 7's `PSModulePath`: Windows PowerShell would load 7's
    // modules by it and then have no `Get-AuthenticodeSignature`.
    let mut child = Command::new("powershell.exe")
        .env_remove("PSModulePath")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(script)
        .args(["-Maker", maker.key(), "-To"])
        .arg(to)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Windows PowerShell does not start: {e}"))?;
    let out = child.stdout.take();
    {
        let mut shared = held(slot);
        if shared.stopped {
            let _ = child.kill();
        }
        shared.child = Some(child);
    }
    let mut why = None;
    let mut out = out.map(BufReader::new);
    let mut bytes = Vec::new();
    while let Some(out) = &mut out {
        bytes.clear();
        if !out.read_until(b'\n', &mut bytes).is_ok_and(|n| n != 0) {
            break;
        }
        match line(&String::from_utf8_lossy(&bytes)) {
            Some(Line::File(at)) => held(slot).at = Some(at),
            Some(Line::Here(done)) => {
                if let Some(at) = &mut held(slot).at {
                    at.done = done;
                }
            }
            Some(Line::Error(text)) => why = Some(text),
            None => continue,
        }
        news();
    }
    // (Its output has ended, so it has too, or is about to.)
    let child = held(slot).child.take();
    let ended = child.map(|mut child| child.wait());
    match (ended, why) {
        (Some(Ok(status)), None) if status.success() => Ok(()),
        (_, Some(why)) => Err(why),
        _ => Err("Windows PowerShell stopped before it was done".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_option_needs_the_files_of_its_own_maker() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let of = |settings: &Settings| lacking(None, settings, root);
        let put = |maker: Maker| {
            for file in maker.files() {
                let file = maker.home(root).join(file);
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, b"x").unwrap();
            }
        };
        let plain = Settings { upscaler: Upscaler::Rockstar, ..Settings::default() };
        assert!(of(&plain).is_empty());
        let fsr = Settings { upscaler: Upscaler::Temporal, ..plain.clone() };
        assert_eq!(of(&fsr), [Maker::Amd]);
        assert!(of(&Settings { fsr4_dll_dir: "D:/mine".into(), ..fsr.clone() }).is_empty(), "the player's own folder");
        put(Maker::Amd);
        assert!(of(&fsr).is_empty());
        if !enginehook_d3d12::gpu_build::is_nvidia() {
            return;
        }
        let dlss = Settings { upscaler: Upscaler::Dlss, ..plain.clone() };
        assert_eq!(of(&dlss), [Maker::Nvidia]);
        assert_eq!(of(&Settings { ray_reconstruction: RayReconstruction::F, ..plain.clone() }), [Maker::Nvidia]);
        let frames = |maker| Settings { frame_generation: FrameGeneration::X2, frame_maker: maker, ..dlss.clone() };
        assert_eq!(of(&frames(FrameMaker::XeMfg)), [Maker::Nvidia, Maker::XeMfg]);
        put(Maker::Nvidia);
        assert!(of(&dlss).is_empty() && of(&frames(FrameMaker::Nvidia)).is_empty());
        assert_eq!(of(&frames(FrameMaker::XeMfg)), [Maker::XeMfg]);
        // SM86 is every file's first value: only who takes it gets it.
        let sm86 = frames(FrameMaker::Sm86);
        assert!(of(&sm86).is_empty() && lacking(Some(&sm86), &sm86, root).is_empty());
        assert_eq!(lacking(Some(&frames(FrameMaker::Nvidia)), &sm86, root), [Maker::Sm86]);
        put(Maker::Sm86);
        assert!(lacking(Some(&frames(FrameMaker::Nvidia)), &sm86, root).is_empty());
        std::fs::remove_file(root.join("streamline/nvngx_dlssd.dll")).unwrap();
        assert_eq!(of(&dlss), [Maker::Nvidia], "half of them");
    }

    #[test]
    fn the_scripts_lines_are_read_and_it_checks_what_it_gets() {
        let at = At { name: "a b.dll".into(), number: 2, of: 3, done: 0, total: 1000 };
        assert_eq!(line("@file 2 3 1000 a b.dll\r\n"), Some(Line::File(at)));
        assert_eq!([line("@at 12"), line("@error no way there")], [Some(Line::Here(12)), Some(Line::Error("no way there".into()))]);
        assert_eq!([line("something"), line("@file 1 x"), line("")], [None, None, None]);
        assert!(["Get-AuthenticodeSignature", "Get-FileHash"].iter().all(|text| SCRIPT.contains(text)));
        for maker in [Maker::Nvidia, Maker::XeMfg, Maker::Sm86, Maker::Amd] {
            assert!(SCRIPT.contains(&format!("{} = @{{", maker.key())));
            assert!(maker.files().iter().all(|file| SCRIPT.contains(&file.replace('/', "\\"))), "{maker:?}");
        }
    }
}
