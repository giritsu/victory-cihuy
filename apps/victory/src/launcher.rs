//! The launcher: what `victory.exe` shows when it is started without
//! arguments (from Explorer, next to the game). It chooses what a run gets
//! ([`choices`]), translates shaders and warms pipelines, and starts the game;
//! each of these is this same executable with the arguments
//! `scripts/play.ps1` gives it.

mod choices;
mod window;

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::{Context, Result};
use choices::Choices;
use windows_sys::Win32::Foundation::HWND;

const TITLE: &str = "game_scarlett_master.exe";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
static BUSY: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Job {
    Shaders,
    Warm,
    WarmAll,
    Play,
}

impl Job {
    fn name(self) -> &'static str {
        match self {
            Job::Shaders => "Translating shaders",
            Job::Warm => "Warming the pipelines you have used",
            Job::WarmAll => "Warming every known pipeline",
            Job::Play => "The game",
        }
    }

    fn arguments(self) -> &'static [&'static str] {
        match self {
            Job::Shaders => &["shaders"],
            Job::Warm => &["warm", "--used"],
            Job::WarmAll => &["warm"],
            Job::Play => &["run"],
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// The folder settings and logs are kept in.
fn home() -> Result<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").context("no LOCALAPPDATA")?;
    Ok(PathBuf::from(local).join("revictory"))
}

/// The folder this executable is in.
fn here() -> PathBuf {
    std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_default()
}

fn read(name: &str) -> String {
    home().ok().and_then(|h| std::fs::read_to_string(h.join(name)).ok()).unwrap_or_default()
}

/// AMD's DLLs (MIT licence, as in `bin/fidelityfx-2.4.0`), so that the
/// executable alone is enough.
const FIDELITYFX: [(&str, &[u8]); 4] = [
    ("LICENSE.txt", include_bytes!("../../../bin/fidelityfx-2.4.0/LICENSE.txt")),
    (
        "amd_fidelityfx_loader_dx12.dll",
        include_bytes!("../../../bin/fidelityfx-2.4.0/amd_fidelityfx_loader_dx12.dll"),
    ),
    (
        "amd_fidelityfx_upscaler_dx12.dll",
        include_bytes!("../../../bin/fidelityfx-2.4.0/amd_fidelityfx_upscaler_dx12.dll"),
    ),
    (
        "amd_fidelityfx_framegeneration_dx12.dll",
        include_bytes!("../../../bin/fidelityfx-2.4.0/amd_fidelityfx_framegeneration_dx12.dll"),
    ),
];

/// The folder of AMD's DLLs: one named in the environment, a `fidelityfx`
/// folder next to us, or our own copies, written out where they are not yet.
fn fidelityfx(home: &Path) -> Result<PathBuf> {
    if let Some(named) = std::env::var_os("VICTORY_FIDELITYFX_DIR").filter(|v| !v.is_empty()) {
        return Ok(named.into());
    }
    let beside = here().join("fidelityfx");
    if beside.join(FIDELITYFX[2].0).is_file() {
        return Ok(beside);
    }
    let own = home.join("fidelityfx-2.4.0");
    std::fs::create_dir_all(&own)?;
    for (name, bytes) in FIDELITYFX {
        let path = own.join(name);
        if std::fs::read(&path).is_ok_and(|there| there == bytes) {
            continue;
        }
        let fresh = own.join(format!("{name}.new"));
        std::fs::write(&fresh, bytes).with_context(|| format!("writing {}", fresh.display()))?;
        std::fs::rename(&fresh, &path).with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(own)
}

/// Whether a `victory.toml` in `dir` names the FidelityFX folder (it is left
/// to it then).
fn toml_names_fidelityfx(dir: &Path) -> bool {
    std::fs::read_to_string(dir.join("victory.toml"))
        .is_ok_and(|text| text.lines().any(|l| l.trim_start().starts_with("fidelityfx_dir")))
}

/// This executable, to do `job` with what is chosen.
fn command(job: Job, c: &Choices, home: &Path, stamp: u64) -> Result<Command> {
    let game = Path::new(&c.exe);
    let dir = game.parent().filter(|p| p.is_dir()).context("The game's executable was not found.")?;
    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.args(job.arguments());
    if job == Job::Play {
        cmd.arg(game).arg("--execute");
        if c.series_s {
            cmd.args(["--console", "series-s"]);
        }
    }
    // (As play.ps1: no settings left over from elsewhere, but where files are.)
    const PATHS: [&str; 4] = ["VICTORY_CONFIG", "VICTORY_CACHE_DIR", "VICTORY_DATA_DIR", "VICTORY_FIDELITYFX_DIR"];
    for (name, _) in std::env::vars_os() {
        let name = name.to_string_lossy().to_uppercase();
        if name.starts_with("VICTORY_") && !PATHS.contains(&name.as_str()) {
            cmd.env_remove(&name);
        }
    }
    cmd.env("VICTORY_GAME_DIR", dir);
    cmd.envs(c.settings(cfg!(feature = "diagnostics")));
    let here = here();
    if !toml_names_fidelityfx(&here) {
        cmd.env("VICTORY_FIDELITYFX_DIR", fidelityfx(home)?);
    }
    cmd.current_dir(&here);
    if c.log && job == Job::Play {
        cmd.env("VICTORY_LOG_FILE", home.join("logs").join(format!("play-{stamp}.log")));
    }
    Ok(cmd)
}

/// Does `jobs` one after the other, up to the first that fails.
fn start(window: HWND, jobs: Vec<Job>, c: Choices) {
    if BUSY.swap(true, Ordering::AcqRel) {
        return;
    }
    let target = window as usize;
    std::thread::spawn(move || {
        let (mut code, mut last) = (0u32, Job::Play);
        for job in jobs {
            last = job;
            window::status(target as HWND, &format!("{} ...", job.name()));
            match one(job, &c, target as HWND) {
                Ok(0) => {}
                Ok(failed) => {
                    code = failed;
                    break;
                }
                Err(e) => {
                    code = u32::MAX;
                    window::say(target as HWND, &format!("{e:#}"));
                    break;
                }
            }
        }
        BUSY.store(false, Ordering::Release);
        window::done(target as HWND, code, last);
    });
}

fn one(job: Job, c: &Choices, window: HWND) -> Result<u32> {
    use std::os::windows::process::CommandExt;
    let home = home()?;
    std::fs::create_dir_all(home.join("logs"))?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_secs();
    let mut cmd = command(job, c, &home, stamp)?;
    if job == Job::Play {
        let out = std::fs::File::create(home.join("logs").join("launcher-output.txt"))?;
        cmd.stdin(Stdio::null()).stdout(out.try_clone()?).stderr(out).creation_flags(CREATE_NO_WINDOW);
    } else {
        cmd.creation_flags(CREATE_NEW_CONSOLE);
    }
    let mut child = cmd.spawn().with_context(|| format!("{} could not be started", job.name()))?;
    if job == Job::Play {
        window::hide(window);
    }
    Ok(child.wait()?.code().unwrap_or(-1) as u32)
}

/// Keeps what the window shows. (What the game's menu saved meanwhile is read
/// again when a run is over, before the window can be used.)
fn keep(c: &Choices) -> Result<()> {
    let home = home()?;
    std::fs::create_dir_all(&home)?;
    std::fs::write(home.join("launcher.txt"), c.own())?;
    std::fs::write(home.join("overlay.txt"), c.menu(&read("overlay.txt")))?;
    Ok(())
}

/// What was kept; the game next to us where none was chosen or it is gone.
fn kept() -> Choices {
    let mut c = Choices::read(&read("launcher.txt"), &read("overlay.txt"));
    let beside = here().join(TITLE);
    if beside.is_file() {
        c.exe = beside.to_string_lossy().into_owned();
    } else if !Path::new(&c.exe).is_file() {
        c.exe = String::new();
    }
    c
}

/// Shows the launcher until it is closed.
pub(crate) fn run() -> Result<()> {
    window::run()
}
