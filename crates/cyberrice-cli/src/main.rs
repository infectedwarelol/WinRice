mod browser;
mod doctor;
mod environment;
mod packages;
mod rice;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Result, bail};
use clap::{Args, Parser, Subcommand};
use cyberrice_core::backup::{self, RevertAction, current_timestamp};
use cyberrice_core::{Palette, PendingChange};
use tracing_subscriber::EnvFilter;

use crate::environment::{UserPaths, load_palette, refuse_root};
use crate::rice::{PlanOptions, RicePlan, build_plan};

#[derive(Parser)]
#[command(
    name = "cyberrice",
    version,
    about = "Install and manage the CyberRice KDE Plasma 6 rice"
)]
struct Cli {
    #[arg(long, global = true, value_name = "FILE")]
    palette: Option<PathBuf>,
    #[arg(short, long, global = true)]
    verbose: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Args, Clone, Copy)]
struct DryRun {
    #[arg(long)]
    dry_run: bool,
}

#[derive(Subcommand)]
enum Command {
    Doctor,
    Install {
        #[command(flatten)]
        dry_run: DryRun,
        #[arg(long)]
        reset_layout: bool,
        #[arg(long)]
        skip_packages: bool,
    },
    Apply {
        #[command(flatten)]
        dry_run: DryRun,
    },
    Backup {
        #[command(flatten)]
        dry_run: DryRun,
    },
    Restore {
        #[command(flatten)]
        dry_run: DryRun,
    },
    Uninstall {
        #[command(flatten)]
        dry_run: DryRun,
    },
}

fn print_diff(pending: &[PendingChange]) {
    for pending_change in pending {
        print!("{}", pending_change.diff);
    }
}

fn print_plan_summary(plan: &RicePlan, palette: &Palette, paths: &UserPaths) {
    let mut targets: Vec<_> = plan
        .pending
        .iter()
        .map(|pending_change| pending_change.change.target())
        .collect();
    targets.sort();
    targets.dedup();
    println!(
        "summary: {} changes across {} files",
        plan.pending.len(),
        targets.len()
    );
    for action in &plan.post_actions {
        println!("then: {}", action.describe(palette, paths));
    }
}

fn apply_plan(
    plan: &RicePlan,
    palette: &Palette,
    paths: &UserPaths,
    is_dry_run: bool,
) -> Result<()> {
    if plan.pending.is_empty() && plan.post_actions.is_empty() {
        println!("already applied, nothing to change");
        return Ok(());
    }
    if is_dry_run {
        print_diff(&plan.pending);
        print_plan_summary(plan, palette, paths);
        return Ok(());
    }
    let report = backup::apply_changes(
        &paths.state,
        &plan.pending,
        &current_timestamp(),
        &mut rice::write_config_key,
    )?;
    if let Some(backup_dir) = &report.backup_dir {
        println!("backup: {}", backup_dir.display());
    }
    println!("changed {} files", report.changed_targets.len());
    rice::run_post_actions(palette, paths, &plan.post_actions)
}

fn ensure_doctor_passes(paths: &UserPaths) -> Result<()> {
    let report = doctor::run_doctor(paths);
    if report.has_fatal() {
        report.print();
        bail!("doctor found fatal issues, fix them or use --dry-run");
    }
    Ok(())
}

fn run_install(
    paths: &UserPaths,
    palette: &Palette,
    is_dry_run: bool,
    should_reset_layout: bool,
    should_skip_packages: bool,
) -> Result<()> {
    if !should_skip_packages {
        let missing = packages::find_missing_packages();
        if is_dry_run {
            for command in packages::describe_install_commands(&missing) {
                println!("would run: {command}");
            }
        } else if !missing.is_empty() {
            packages::install_missing_packages(&missing)?;
        }
    }
    if !is_dry_run {
        ensure_doctor_passes(paths)?;
    }
    let plan = build_plan(
        palette,
        paths,
        PlanOptions {
            should_reset_layout,
        },
    )?;
    apply_plan(&plan, palette, paths, is_dry_run)?;
    println!("login theme is staged, install it system-wide with:");
    for hint in rice::sddm_install_hint(palette, paths) {
        println!("  {hint}");
    }
    Ok(())
}

fn print_revert_actions(actions: &[RevertAction]) {
    for action in actions {
        println!("{}", action.describe());
    }
}

fn run_restore(paths: &UserPaths, is_dry_run: bool) -> Result<()> {
    let plan = backup::plan_restore(&paths.state)?;
    println!("backup: {}", plan.backup_dir.display());
    print_revert_actions(&plan.actions);
    if is_dry_run {
        return Ok(());
    }
    backup::execute_revert(&plan.actions)?;
    let retired = backup::finish_restore(&paths.state, &plan.backup_dir)?;
    println!("restored, backup retired to {}", retired.display());
    Ok(())
}

fn run_uninstall(paths: &UserPaths, is_dry_run: bool) -> Result<()> {
    let actions = backup::plan_uninstall(&paths.state)?;
    if actions.is_empty() {
        println!("nothing installed by cyberrice");
        return Ok(());
    }
    print_revert_actions(&actions);
    if is_dry_run {
        return Ok(());
    }
    backup::execute_revert(&actions)?;
    backup::finish_uninstall(&paths.state)?;
    println!("uninstalled, log out and back in to reload every setting");
    Ok(())
}

fn run_backup(paths: &UserPaths, palette: &Palette, is_dry_run: bool) -> Result<()> {
    let plan = build_plan(palette, paths, PlanOptions::default())?;
    let targets: Vec<PathBuf> = rice::every_target(&plan, palette, paths)?
        .into_iter()
        .filter(|target| target.is_file())
        .collect();
    if is_dry_run {
        for target in &targets {
            println!("would back up {}", target.display());
        }
        return Ok(());
    }
    let backup_dir = backup::create_snapshot(&paths.state, &targets, &current_timestamp())?;
    println!(
        "backed up {} files to {}",
        targets.len(),
        backup_dir.display()
    );
    Ok(())
}

fn run(cli: Cli) -> Result<ExitCode> {
    let paths = UserPaths::discover()?;
    if let Command::Doctor = cli.command {
        let report = doctor::run_doctor(&paths);
        report.print();
        return Ok(if report.has_fatal() {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        });
    }
    refuse_root()?;
    let palette = load_palette(cli.palette.as_deref(), &paths)?;
    match cli.command {
        Command::Doctor => {}
        Command::Install {
            dry_run,
            reset_layout,
            skip_packages,
        } => run_install(
            &paths,
            &palette,
            dry_run.dry_run,
            reset_layout,
            skip_packages,
        )?,
        Command::Apply { dry_run } => {
            if !dry_run.dry_run {
                ensure_doctor_passes(&paths)?;
            }
            let plan = build_plan(&palette, &paths, PlanOptions::default())?;
            apply_plan(&plan, &palette, &paths, dry_run.dry_run)?;
        }
        Command::Backup { dry_run } => run_backup(&paths, &palette, dry_run.dry_run)?,
        Command::Restore { dry_run } => run_restore(&paths, dry_run.dry_run)?,
        Command::Uninstall { dry_run } => run_uninstall(&paths, dry_run.dry_run)?,
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let default_level = if cli.verbose { "debug" } else { "info" };
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_level)),
        )
        .with_writer(std::io::stderr)
        .without_time()
        .with_target(false)
        .init();
    match run(cli) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
