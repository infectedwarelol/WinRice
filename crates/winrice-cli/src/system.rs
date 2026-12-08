use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

pub fn find_executable(program: &str) -> Option<PathBuf> {
    let search_path = std::env::var_os("PATH")?;
    std::env::split_paths(&search_path)
        .map(|directory| directory.join(program))
        .find(|candidate| {
            candidate.metadata().is_ok_and(|metadata| {
                metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
            })
        })
}

pub fn has_executable(program: &str) -> bool {
    find_executable(program).is_some()
}

pub fn is_running_as_root() -> bool {
    std::fs::metadata("/proc/self").is_ok_and(|metadata| metadata.uid() == 0)
}

pub fn run_checked<S: AsRef<str>>(program: &str, arguments: &[S]) -> Result<()> {
    tracing::debug!(program, arguments = ?arguments.iter().map(AsRef::as_ref).collect::<Vec<_>>(), "running");
    let status = Command::new(program)
        .args(arguments.iter().map(AsRef::as_ref))
        .stdin(Stdio::null())
        .status()
        .with_context(|| format!("cannot start {program}"))?;
    if !status.success() {
        bail!("{program} exited with {status}");
    }
    Ok(())
}

pub fn run_interactive<S: AsRef<str>>(program: &str, arguments: &[S]) -> Result<()> {
    let status = Command::new(program)
        .args(arguments.iter().map(AsRef::as_ref))
        .status()
        .with_context(|| format!("cannot start {program}"))?;
    if !status.success() {
        bail!("{program} exited with {status}");
    }
    Ok(())
}

pub fn run_if_available<S: AsRef<str>>(program: &str, arguments: &[S]) -> Result<()> {
    if !has_executable(program) {
        tracing::warn!(program, "skipped, command not found");
        return Ok(());
    }
    run_checked(program, arguments)
}

pub fn capture_output<S: AsRef<str>>(program: &str, arguments: &[S]) -> Option<String> {
    let output = Command::new(program)
        .args(arguments.iter().map(AsRef::as_ref))
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}
