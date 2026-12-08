use std::ffi::OsStr;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use cyberrice_core::{Palette, StateLayout};

const EMBEDDED_PALETTE: &str = include_str!("../../../palette.toml");

#[derive(Debug, Clone)]
pub struct UserPaths {
    pub config: PathBuf,
    pub data: PathBuf,
    pub state: StateLayout,
}

impl UserPaths {
    pub fn discover() -> Result<Self> {
        let home = dirs::home_dir().context("cannot determine home directory")?;
        let config = dirs::config_dir().context("cannot determine config directory")?;
        let data = dirs::data_dir().context("cannot determine data directory")?;
        let state_root = data.join("cyberrice");
        Ok(UserPaths {
            state: StateLayout { home, state_root },
            config,
            data,
        })
    }

    pub fn user_palette(&self) -> PathBuf {
        self.config.join("cyberrice").join("palette.toml")
    }
}

pub fn load_palette(explicit_path: Option<&Path>, paths: &UserPaths) -> Result<Palette> {
    if let Some(path) = explicit_path {
        return Palette::load(path)
            .with_context(|| format!("cannot load palette {}", path.display()));
    }
    let user_palette = paths.user_palette();
    if user_palette.is_file() {
        return Palette::load(&user_palette)
            .with_context(|| format!("cannot load palette {}", user_palette.display()));
    }
    Ok(Palette::parse(EMBEDDED_PALETTE)?)
}

pub fn is_running_as_root() -> bool {
    std::fs::metadata("/proc/self").is_ok_and(|metadata| metadata.uid() == 0)
}

pub fn refuse_root() -> Result<()> {
    if is_running_as_root() {
        bail!("refusing to run as root, run cyberrice as your normal user");
    }
    Ok(())
}

pub fn find_executable(name: &str) -> Option<PathBuf> {
    let search_path = std::env::var_os("PATH")?;
    std::env::split_paths(&search_path)
        .map(|directory| directory.join(name))
        .find(|candidate| {
            std::fs::metadata(candidate)
                .is_ok_and(|metadata| metadata.is_file() && metadata.mode() & 0o111 != 0)
        })
}

pub fn has_executable(name: &str) -> bool {
    find_executable(name).is_some()
}

pub fn capture_stdout<I, S>(program: &str, arguments: I) -> Option<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let output = Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn run_checked<I, S>(program: &str, arguments: I) -> Result<()>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let arguments: Vec<S> = arguments.into_iter().collect();
    tracing::debug!(program, "running command");
    let status = Command::new(program)
        .args(&arguments)
        .status()
        .with_context(|| format!("cannot start {program}"))?;
    if !status.success() {
        bail!("{program} exited with {status}");
    }
    Ok(())
}

pub fn spawn_detached<I, S>(program: &str, arguments: I) -> Result<()>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    Command::new(program)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .with_context(|| format!("cannot start {program}"))?;
    Ok(())
}

pub fn is_directory_writable(directory: &Path) -> bool {
    if std::fs::create_dir_all(directory).is_err() {
        return false;
    }
    let probe = directory.join(".cyberrice-write-probe");
    let is_writable = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .is_ok();
    if is_writable {
        let _ = std::fs::remove_file(&probe);
    }
    is_writable
}
