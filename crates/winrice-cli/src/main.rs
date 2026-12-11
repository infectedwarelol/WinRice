mod doctor;
mod mode;
mod packages;
mod paths;
mod plan;
mod stats;
mod system;

use std::process::ExitCode;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use winrice_core::backup::{
    apply_changes, create_snapshot, current_timestamp, execute_revert, finish_restore,
    finish_uninstall, plan_restore, plan_uninstall, write_atomically,
};
use winrice_core::{Change, ConfigKey, Mode, Palette, PendingChange, plan_changes};
use winrice_theme_gen::{SPECTACLE_SERVICE, TICK_TIMER};
use winrice_wallpaper::{file_name, rotation_index};
use tracing_subscriber::EnvFilter;

use crate::mode::{ModeSetting, read_setting, resolve_mode, unix_now};
use crate::paths::UserPaths;
use crate::plan::{PostAction, Scope, build_changes, color_scheme_name, post_actions};
use crate::system::{has_executable, is_running_as_root, run_checked, run_if_available};

#[derive(Parser)]
#[command(
    name = "winrice",
    version,
    about = "Y2K cybercore and Frutiger Aero desktop for KDE Plasma 6"
)]
struct Cli {
    #[arg(
        long,
        global = true,
        help = "Show what would change without writing anything"
    )]
    dry_run: bool,
    #[arg(short, long, global = true, help = "Print full diffs and debug logs")]
    verbose: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Install packages, the Look-and-Feel package, and apply the theme")]
    Install {
        #[arg(long, help = "Do not install missing pacman packages")]
        skip_packages: bool,
    },
    #[command(about = "Write every generated file and setting for the current mode")]
    Apply,
    #[command(about = "Set light, dark, or sunrise and sunset based auto mode")]
    Mode { setting: ModeSetting },
    #[command(about = "Snapshot every file WinRice manages")]
    Backup,
    #[command(about = "Restore files from the latest backup")]
    Restore,
    #[command(about = "Restore original files and remove files WinRice created")]
    Uninstall,
    #[command(about = "Check the session, tools, packages, and fonts")]
    Doctor,
    #[command(hide = true)]
    Stats,
    #[command(hide = true)]
    Tick,
}

struct Session {
    paths: UserPaths,
    palette: Palette,
    is_dry_run: bool,
    is_verbose: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let default_level = if cli.verbose { "debug" } else { "info" };
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_level)),
        )
        .with_target(false)
        .without_time()
        .with_writer(std::io::stderr)
        .init();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let paths = UserPaths::discover()?;
    if matches!(cli.command, Command::Doctor) {
        return doctor::run(&paths);
    }
    let palette = Palette::load(&paths.palette())?;
    if matches!(cli.command, Command::Stats) {
        return stats::print(&palette, read_setting(&paths)?);
    }
    if is_running_as_root() {
        bail!("refusing to run as root; run winrice as your own user");
    }
    let session = Session {
        paths,
        palette,
        is_dry_run: cli.dry_run,
        is_verbose: cli.verbose,
    };
    match cli.command {
        Command::Install { skip_packages } => install(&session, skip_packages),
        Command::Apply => apply(&session, Scope::Apply, None),
        Command::Mode { setting } => apply(&session, Scope::Apply, Some(setting)),
        Command::Backup => backup(&session),
        Command::Restore => restore(&session),
        Command::Uninstall => uninstall(&session),
        Command::Tick => apply(&session, Scope::Apply, None),
        Command::Doctor | Command::Stats => Ok(()),
    }
}

fn install(session: &Session, skip_packages: bool) -> Result<()> {
    if let Err(error) = doctor::run(&session.paths) {
        bail!("{error:#}; fix the fatal items before installing");
    }
    if !skip_packages {
        packages::install_missing(session.is_dry_run)?;
    }
    apply(session, Scope::Install, None)?;
    if !session.is_dry_run {
        println!(
            "sddm: theme staged at {}; to enable it run: sudo cp -r {} /usr/share/sddm/themes/ and set Current=winrice under [Theme] in /etc/sddm.conf.d/winrice.conf",
            session.paths.sddm_stage().display(),
            session.paths.sddm_stage().display()
        );
    }
    Ok(())
}

fn write_config_key(config_key: &ConfigKey) -> Result<(), String> {
    let mut arguments = vec!["--file".to_owned(), config_key.file.display().to_string()];
    for group in &config_key.groups {
        arguments.push("--group".to_owned());
        arguments.push(group.clone());
    }
    arguments.push("--key".to_owned());
    arguments.push(config_key.key.clone());
    arguments.push(config_key.value.clone());
    run_checked("kwriteconfig6", &arguments).map_err(|error| format!("{error:#}"))
}

fn diff_counts(diff: &str) -> (usize, usize) {
    let added = diff
        .lines()
        .filter(|line| line.starts_with('+') && !line.starts_with("+++"))
        .count();
    let removed = diff
        .lines()
        .filter(|line| line.starts_with('-') && !line.starts_with("---"))
        .count();
    (added, removed)
}

fn print_pending(pending: &[PendingChange], is_verbose: bool) {
    let mut files = 0;
    let mut binaries = 0;
    let mut keys = 0;
    let mut external = 0;
    for item in pending {
        if is_verbose {
            print!("{}", item.diff);
            continue;
        }
        let target = item.change.target().display();
        match &item.change {
            Change::WriteFile { .. } => {
                files += 1;
                let (added, removed) = diff_counts(&item.diff);
                let marker = if item.diff.starts_with("--- /dev/null") {
                    "+"
                } else {
                    "~"
                };
                println!("{marker} {target} (+{added} -{removed})");
            }
            Change::WriteBinary { contents, .. } => {
                binaries += 1;
                println!("b {target} ({} bytes)", contents.len());
            }
            Change::SetConfigKey(config_key) => {
                keys += 1;
                println!(
                    "k {target} {}{}={}",
                    config_key.group_header(),
                    config_key.key,
                    config_key.value
                );
            }
            Change::ExternalEdit { description, .. } => {
                external += 1;
                println!("! {target}: {description}");
            }
        }
    }
    if !is_verbose {
        println!(
            "summary: {files} text files, {binaries} binary files, {keys} config keys, {external} external edits"
        );
    }
}

fn run_post_actions(actions: &[PostAction]) {
    for action in actions {
        tracing::info!("{}", action.describe());
        let outcome = match action {
            PostAction::ApplyLookAndFeel => run_if_available(
                "plasma-apply-lookandfeel",
                &["--apply", plan::LOOK_AND_FEEL_ID, "--resetLayout"],
            ),
            PostAction::ApplyColorScheme {
                mode,
                needs_refresh,
            } => {
                if *needs_refresh {
                    let other = if mode.is_dark() {
                        Mode::Light
                    } else {
                        Mode::Dark
                    };
                    let _ =
                        run_if_available("plasma-apply-colorscheme", &[color_scheme_name(other)]);
                }
                run_if_available("plasma-apply-colorscheme", &[color_scheme_name(*mode)])
            }
            PostAction::ApplyCursor => run_if_available(
                "plasma-apply-cursortheme",
                &[winrice_theme_gen::cursor::THEME_NAME],
            ),
            PostAction::ReloadUserUnits => {
                run_if_available("systemctl", &["--user", "daemon-reload"]).and_then(|()| {
                    run_if_available("systemctl", &["--user", "enable", "--now", TICK_TIMER])
                        .and_then(|()| {
                            run_if_available(
                                "systemctl",
                                &["--user", "enable", "--now", SPECTACLE_SERVICE],
                            )
                        })
                })
            }
            PostAction::ReconfigureKWin => run_if_available(
                "gdbus",
                &[
                    "call",
                    "--session",
                    "--dest",
                    "org.kde.KWin",
                    "--object-path",
                    "/KWin",
                    "--method",
                    "org.kde.KWin.reconfigure",
                ],
            ),
            PostAction::RestartPlasmaHint => {
                println!(
                    "hint: run `systemctl --user restart plasma-plasmashell` to reload widgets"
                );
                Ok(())
            }
        };
        if let Err(error) = outcome {
            tracing::warn!("{}: {error:#}", action.describe());
        }
    }
}

fn sync_wallpaper(session: &Session, mode: Mode, is_forced: bool) -> Result<()> {
    let target = match session.palette.wallpaper.for_mode(mode) {
        Some(fixed) => session.paths.wallpapers().join(fixed),
        None => {
            let index = rotation_index(u64::try_from(unix_now()).unwrap_or_default());
            session.paths.wallpapers().join(file_name(mode, index))
        }
    };
    let target_text = target.display().to_string();
    let state = session.paths.wallpaper_state();
    let applied = std::fs::read_to_string(&state).unwrap_or_default();
    if applied.trim() == target_text && !is_forced {
        return Ok(());
    }
    if session.is_dry_run {
        println!("wallpaper: would set {target_text}");
        return Ok(());
    }
    if !target.is_file() {
        tracing::warn!("wallpaper {target_text} missing, run winrice apply");
        return Ok(());
    }
    if !has_executable("plasma-apply-wallpaperimage") {
        tracing::warn!("plasma-apply-wallpaperimage not found, wallpaper unchanged");
        return Ok(());
    }
    run_checked("plasma-apply-wallpaperimage", &[target_text.as_str()])?;
    write_atomically(&state, format!("{target_text}\n"))?;
    Ok(())
}

fn apply(session: &Session, scope: Scope, new_setting: Option<ModeSetting>) -> Result<()> {
    let paths = &session.paths;
    let setting = match new_setting {
        Some(setting) => setting,
        None => read_setting(paths)?,
    };
    let mode = resolve_mode(setting, &session.palette, unix_now());
    tracing::info!("mode setting {setting}, resolved to {mode}");
    let mut changes = build_changes(paths, &session.palette, mode, scope)?;
    if let Some(setting) = new_setting {
        changes.push(Change::WriteFile {
            target: paths.mode_file(),
            contents: format!("{setting}\n"),
        });
    }
    let pending = plan::drop_effective_matches(plan_changes(changes)?)?;
    let actions = post_actions(paths, &pending, mode, scope);
    if session.is_dry_run {
        print_pending(&pending, session.is_verbose);
        for action in &actions {
            println!("then: {}", action.describe());
        }
        return sync_wallpaper(session, mode, scope == Scope::Install);
    }
    if pending.is_empty() {
        tracing::info!("already up to date");
    } else {
        let report = apply_changes(
            &paths.state,
            &pending,
            &current_timestamp(),
            &mut write_config_key,
        )?;
        if let Some(backup_dir) = report.backup_dir {
            println!("backup: {}", backup_dir.display());
        }
        println!("changed: {} targets", report.changed_targets.len());
    }
    run_post_actions(&actions);
    let is_mode_switch = actions
        .iter()
        .any(|action| matches!(action, PostAction::ApplyColorScheme { .. }));
    sync_wallpaper(session, mode, scope == Scope::Install || is_mode_switch)
}

fn backup(session: &Session) -> Result<()> {
    let paths = &session.paths;
    let mode = resolve_mode(read_setting(paths)?, &session.palette, unix_now());
    let targets: Vec<_> = build_changes(paths, &session.palette, mode, Scope::Install)?
        .iter()
        .map(|change| change.target().to_path_buf())
        .filter(|target| target.is_file())
        .collect();
    if session.is_dry_run {
        println!("dry-run: would back up {} existing files", targets.len());
        return Ok(());
    }
    let backup_dir = create_snapshot(&paths.state, &targets, &current_timestamp())?;
    println!("backup: {} ({} files)", backup_dir.display(), targets.len());
    Ok(())
}

fn restore(session: &Session) -> Result<()> {
    let plan = plan_restore(&session.paths.state)?;
    println!("restore from {}", plan.backup_dir.display());
    for action in &plan.actions {
        println!("  {}", action.describe());
    }
    if session.is_dry_run {
        return Ok(());
    }
    execute_revert(&plan.actions)?;
    let retired = finish_restore(&session.paths.state, &plan.backup_dir)?;
    println!("restored, backup retired to {}", retired.display());
    Ok(())
}

fn uninstall(session: &Session) -> Result<()> {
    let actions = plan_uninstall(&session.paths.state)?;
    for action in &actions {
        println!("  {}", action.describe());
    }
    if session.is_dry_run {
        println!("dry-run: would disable {TICK_TIMER} and {SPECTACLE_SERVICE}");
        return Ok(());
    }
    let _ = run_if_available("systemctl", &["--user", "disable", "--now", TICK_TIMER]);
    let _ = run_if_available(
        "systemctl",
        &["--user", "disable", "--now", SPECTACLE_SERVICE],
    );
    execute_revert(&actions)?;
    finish_uninstall(&session.paths.state)?;
    match std::fs::remove_file(session.paths.wallpaper_state()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    println!("uninstalled; log out and back in, or pick another global theme in System Settings");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use winrice_core::StateLayout;
    use std::path::PathBuf;

    struct TestHome {
        root: PathBuf,
    }

    impl TestHome {
        fn new(name: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("winrice-cli-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            TestHome { root }
        }

        fn paths(&self) -> UserPaths {
            UserPaths {
                home: self.root.clone(),
                config: self.root.join(".config"),
                data: self.root.join(".local/share"),
                bin: self.root.join(".local/bin"),
                state: StateLayout {
                    home: self.root.clone(),
                    state_root: self.root.join(".local/share/winrice"),
                },
                repository: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."),
            }
        }
    }

    impl Drop for TestHome {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    fn file_writes(pending: &[PendingChange]) -> usize {
        pending
            .iter()
            .filter(|item| {
                matches!(
                    item.change,
                    Change::WriteFile { .. } | Change::WriteBinary { .. }
                )
            })
            .count()
    }

    #[test]
    fn dry_run_plan_writes_nothing_and_second_apply_has_no_file_diff() {
        let home = TestHome::new("idempotent");
        let paths = home.paths();
        let palette = Palette::load(&paths.shipped_palette()).unwrap();
        let pending =
            plan_changes(build_changes(&paths, &palette, Mode::Dark, Scope::Apply).unwrap())
                .unwrap();
        assert!(file_writes(&pending) > 50);
        assert!(!paths.config.exists() && !paths.data.join("plasma").exists());
        let wallpaper_diff = pending
            .iter()
            .find(|item| item.change.target().ends_with("winrice-dark-1.svg"))
            .unwrap();
        assert!(wallpaper_diff.diff.starts_with("--- /dev/null"));

        let mut ignore_keys = |_: &ConfigKey| Ok(());
        apply_changes(&paths.state, &pending, "20260101T000000Z", &mut ignore_keys).unwrap();
        let second =
            plan_changes(build_changes(&paths, &palette, Mode::Dark, Scope::Apply).unwrap())
                .unwrap();
        assert_eq!(file_writes(&second), 0);

        let switched =
            plan_changes(build_changes(&paths, &palette, Mode::Light, Scope::Apply).unwrap())
                .unwrap();
        assert!(
            switched
                .iter()
                .any(|item| item.change.target().ends_with("WinRice.profile"))
        );
        assert!(
            !switched
                .iter()
                .any(|item| item.change.target().ends_with("WinRiceDark.colors"))
        );
    }

    #[test]
    fn counts_diff_lines_without_headers() {
        assert_eq!(diff_counts("--- a\n+++ b\n@@\n-old\n+new\n+more\n"), (2, 1));
    }
}
