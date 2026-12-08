use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::change::{Change, ConfigKey, PendingChange};
use crate::error::{CoreError, io_error};

const MANIFEST_FILE: &str = "manifest.toml";
const LEDGER_FILE: &str = "ledger.toml";
const BACKUP_FILES_DIR: &str = "files";
const RESTORED_SUFFIX: &str = ".restored";
const STAGING_SUFFIX: &str = "winrice-new";
const RECENT_BACKUPS_KEPT: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateLayout {
    pub home: PathBuf,
    pub state_root: PathBuf,
}

impl StateLayout {
    pub fn backup_root(&self) -> PathBuf {
        self.state_root.join("backup")
    }

    pub fn ledger_path(&self) -> PathBuf {
        self.state_root.join(LEDGER_FILE)
    }

    fn relative_to_home<'a>(&self, target: &'a Path) -> Result<&'a Path, CoreError> {
        target
            .strip_prefix(&self.home)
            .map_err(|_| CoreError::OutsideHome(target.to_path_buf()))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ManifestEntry {
    pub target: PathBuf,
    pub existed_before: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct BackupManifest {
    pub created_at: String,
    pub entries: Vec<ManifestEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LedgerEntry {
    pub target: PathBuf,
    pub is_created_by_winrice: bool,
    pub backup_dir: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Ledger {
    pub entries: Vec<LedgerEntry>,
}

impl Ledger {
    pub fn load(path: &Path) -> Result<Self, CoreError> {
        match std::fs::read_to_string(path) {
            Ok(contents) => Ok(toml::from_str(&contents)?),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Ledger::default()),
            Err(error) => Err(io_error(path)(error)),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), CoreError> {
        write_atomically(path, &toml::to_string_pretty(self)?)
    }

    pub fn contains(&self, target: &Path) -> bool {
        self.entries.iter().any(|entry| entry.target == target)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevertAction {
    Restore { target: PathBuf, from: PathBuf },
    Remove { target: PathBuf },
}

impl RevertAction {
    pub fn describe(&self) -> String {
        match self {
            RevertAction::Restore { target, from } => {
                format!("restore {} from {}", target.display(), from.display())
            }
            RevertAction::Remove { target } => format!("remove {}", target.display()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestorePlan {
    pub backup_dir: PathBuf,
    pub actions: Vec<RevertAction>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ApplyReport {
    pub backup_dir: Option<PathBuf>,
    pub changed_targets: Vec<PathBuf>,
}

pub fn format_utc_timestamp(seconds_since_epoch: u64) -> String {
    let days = (seconds_since_epoch / 86_400) as i64;
    let seconds_of_day = seconds_since_epoch % 86_400;
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z",
        seconds_of_day / 3_600,
        (seconds_of_day % 3_600) / 60,
        seconds_of_day % 60
    )
}

pub fn current_timestamp() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    format_utc_timestamp(seconds)
}

pub fn write_atomically(target: &Path, contents: impl AsRef<[u8]>) -> Result<(), CoreError> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(io_error(parent))?;
    }
    let staging = target.with_extension(STAGING_SUFFIX);
    std::fs::write(&staging, contents.as_ref()).map_err(io_error(&staging))?;
    std::fs::rename(&staging, target).map_err(io_error(target))
}

fn copy_with_parents(from: &Path, to: &Path) -> Result<(), CoreError> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(io_error(parent))?;
    }
    std::fs::copy(from, to).map_err(io_error(from))?;
    Ok(())
}

fn create_unique_backup_dir(layout: &StateLayout, timestamp: &str) -> Result<PathBuf, CoreError> {
    let backup_root = layout.backup_root();
    std::fs::create_dir_all(&backup_root).map_err(io_error(&backup_root))?;
    let mut candidate = backup_root.join(timestamp);
    let mut attempt = 1;
    while candidate.exists() {
        candidate = backup_root.join(format!("{timestamp}-{attempt}"));
        attempt += 1;
    }
    std::fs::create_dir(&candidate).map_err(io_error(&candidate))?;
    Ok(candidate)
}

fn backup_file_path(
    layout: &StateLayout,
    backup_dir: &Path,
    target: &Path,
) -> Result<PathBuf, CoreError> {
    Ok(backup_dir
        .join(BACKUP_FILES_DIR)
        .join(layout.relative_to_home(target)?))
}

fn write_backup(
    layout: &StateLayout,
    targets: &BTreeSet<PathBuf>,
    timestamp: &str,
) -> Result<(PathBuf, BackupManifest), CoreError> {
    for target in targets {
        layout.relative_to_home(target)?;
    }
    let backup_dir = create_unique_backup_dir(layout, timestamp)?;
    let mut manifest = BackupManifest {
        created_at: timestamp.to_owned(),
        entries: Vec::new(),
    };
    for target in targets {
        let existed_before = target.is_file();
        if existed_before {
            copy_with_parents(target, &backup_file_path(layout, &backup_dir, target)?)?;
        }
        manifest.entries.push(ManifestEntry {
            target: target.clone(),
            existed_before,
        });
    }
    write_atomically(
        &backup_dir.join(MANIFEST_FILE),
        &toml::to_string_pretty(&manifest)?,
    )?;
    Ok((backup_dir, manifest))
}

pub fn create_snapshot(
    layout: &StateLayout,
    targets: &[PathBuf],
    timestamp: &str,
) -> Result<PathBuf, CoreError> {
    let existing: BTreeSet<PathBuf> = targets
        .iter()
        .filter(|target| target.is_file())
        .cloned()
        .collect();
    Ok(write_backup(layout, &existing, timestamp)?.0)
}

pub fn apply_changes(
    layout: &StateLayout,
    pending: &[PendingChange],
    timestamp: &str,
    write_config_key: &mut dyn FnMut(&ConfigKey) -> Result<(), String>,
) -> Result<ApplyReport, CoreError> {
    if pending.is_empty() {
        return Ok(ApplyReport::default());
    }
    let targets: BTreeSet<PathBuf> = pending
        .iter()
        .map(|pending_change| pending_change.change.target().to_path_buf())
        .collect();
    let (backup_dir, manifest) = write_backup(layout, &targets, timestamp)?;

    let ledger_path = layout.ledger_path();
    let mut ledger = Ledger::load(&ledger_path)?;
    for entry in &manifest.entries {
        if ledger.contains(&entry.target) {
            continue;
        }
        ledger.entries.push(LedgerEntry {
            target: entry.target.clone(),
            is_created_by_winrice: !entry.existed_before,
            backup_dir: backup_dir.clone(),
        });
    }
    ledger.save(&ledger_path)?;
    prune_backups(layout, &ledger, RECENT_BACKUPS_KEPT)?;

    for pending_change in pending {
        match &pending_change.change {
            Change::WriteFile { target, contents } => write_atomically(target, contents)?,
            Change::WriteBinary { target, contents } => write_atomically(target, contents)?,
            Change::SetConfigKey(config_key) => {
                if let Some(parent) = config_key.file.parent() {
                    std::fs::create_dir_all(parent).map_err(io_error(parent))?;
                }
                write_config_key(config_key).map_err(|message| CoreError::ConfigWrite {
                    path: config_key.file.clone(),
                    message,
                })?;
            }
            Change::ExternalEdit { .. } => {}
        }
    }
    Ok(ApplyReport {
        backup_dir: Some(backup_dir),
        changed_targets: targets.into_iter().collect(),
    })
}

fn is_active_backup(path: &Path) -> bool {
    path.join(MANIFEST_FILE).is_file()
        && !path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(RESTORED_SUFFIX))
}

pub fn find_latest_backup(layout: &StateLayout) -> Result<PathBuf, CoreError> {
    let backup_root = layout.backup_root();
    let entries = match std::fs::read_dir(&backup_root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(CoreError::NoBackup(backup_root));
        }
        Err(error) => return Err(io_error(&backup_root)(error)),
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| is_active_backup(path))
        .max()
        .ok_or(CoreError::NoBackup(backup_root))
}

pub fn load_manifest(backup_dir: &Path) -> Result<BackupManifest, CoreError> {
    let manifest_path = backup_dir.join(MANIFEST_FILE);
    let contents = std::fs::read_to_string(&manifest_path).map_err(io_error(&manifest_path))?;
    Ok(toml::from_str(&contents)?)
}

pub fn plan_restore(layout: &StateLayout) -> Result<RestorePlan, CoreError> {
    let backup_dir = find_latest_backup(layout)?;
    let manifest = load_manifest(&backup_dir)?;
    let mut actions = Vec::new();
    for entry in manifest.entries {
        if entry.existed_before {
            let from = backup_file_path(layout, &backup_dir, &entry.target)?;
            actions.push(RevertAction::Restore {
                target: entry.target,
                from,
            });
            continue;
        }
        if entry.target.exists() {
            actions.push(RevertAction::Remove {
                target: entry.target,
            });
        }
    }
    Ok(RestorePlan {
        backup_dir,
        actions,
    })
}

pub fn plan_uninstall(layout: &StateLayout) -> Result<Vec<RevertAction>, CoreError> {
    let ledger = Ledger::load(&layout.ledger_path())?;
    let mut actions = Vec::new();
    for entry in ledger.entries {
        if entry.is_created_by_winrice {
            if entry.target.exists() {
                actions.push(RevertAction::Remove {
                    target: entry.target,
                });
            }
            continue;
        }
        let from = backup_file_path(layout, &entry.backup_dir, &entry.target)?;
        actions.push(RevertAction::Restore {
            target: entry.target,
            from,
        });
    }
    Ok(actions)
}

pub fn execute_revert(actions: &[RevertAction]) -> Result<(), CoreError> {
    for action in actions {
        match action {
            RevertAction::Restore { target, from } => copy_with_parents(from, target)?,
            RevertAction::Remove { target } => match std::fs::remove_file(target) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(io_error(target)(error)),
            },
        }
    }
    Ok(())
}

pub fn finish_restore(layout: &StateLayout, backup_dir: &Path) -> Result<PathBuf, CoreError> {
    let ledger_path = layout.ledger_path();
    let mut ledger = Ledger::load(&ledger_path)?;
    ledger
        .entries
        .retain(|entry| entry.backup_dir != backup_dir);
    ledger.save(&ledger_path)?;
    let mut retired_name = backup_dir.as_os_str().to_owned();
    retired_name.push(RESTORED_SUFFIX);
    let retired = PathBuf::from(retired_name);
    std::fs::rename(backup_dir, &retired).map_err(io_error(backup_dir))?;
    Ok(retired)
}

pub fn finish_uninstall(layout: &StateLayout) -> Result<(), CoreError> {
    let ledger_path = layout.ledger_path();
    match std::fs::remove_file(&ledger_path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_error(&ledger_path)(error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::change::plan_changes;

    struct TestHome {
        root: PathBuf,
    }

    impl TestHome {
        fn new(name: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("winrice-test-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            TestHome { root }
        }

        fn layout(&self) -> StateLayout {
            StateLayout {
                home: self.root.clone(),
                state_root: self.root.join(".local/share/winrice"),
            }
        }
    }

    impl Drop for TestHome {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    fn write_key_as_plain_line(config_key: &ConfigKey) -> Result<(), String> {
        let contents = format!(
            "{}\n{}={}\n",
            config_key.group_header(),
            config_key.key,
            config_key.value
        );
        std::fs::write(&config_key.file, contents).map_err(|error| error.to_string())
    }

    #[test]
    fn formats_known_timestamps() {
        assert_eq!(format_utc_timestamp(0), "19700101T000000Z");
        assert_eq!(format_utc_timestamp(1_000_000_000), "20010909T014640Z");
        assert_eq!(format_utc_timestamp(951_782_400), "20000229T000000Z");
    }

    #[test]
    fn apply_backs_up_existing_and_records_created_files() {
        let home = TestHome::new("apply");
        let layout = home.layout();
        let existing = home.root.join(".config/existing.conf");
        let created = home.root.join(".config/created.conf");
        std::fs::create_dir_all(existing.parent().unwrap()).unwrap();
        std::fs::write(&existing, "user content\n").unwrap();

        let changes = vec![
            Change::WriteFile {
                target: existing.clone(),
                contents: "rice content\n".to_owned(),
            },
            Change::WriteFile {
                target: created.clone(),
                contents: "new file\n".to_owned(),
            },
        ];
        let pending = plan_changes(changes.clone()).unwrap();
        assert_eq!(pending.len(), 2);
        let report = apply_changes(
            &layout,
            &pending,
            "20260101T000000Z",
            &mut write_key_as_plain_line,
        )
        .unwrap();
        let backup_dir = report.backup_dir.unwrap();

        let manifest = load_manifest(&backup_dir).unwrap();
        assert_eq!(manifest.entries.len(), 2);
        assert!(
            manifest
                .entries
                .iter()
                .any(|entry| entry.target == existing && entry.existed_before)
        );
        assert!(
            manifest
                .entries
                .iter()
                .any(|entry| entry.target == created && !entry.existed_before)
        );
        assert_eq!(
            std::fs::read_to_string(backup_dir.join("files/.config/existing.conf")).unwrap(),
            "user content\n"
        );

        let ledger = Ledger::load(&layout.ledger_path()).unwrap();
        assert!(
            ledger
                .entries
                .iter()
                .any(|entry| entry.target == created && entry.is_created_by_winrice)
        );
        assert!(
            ledger
                .entries
                .iter()
                .any(|entry| entry.target == existing && !entry.is_created_by_winrice)
        );

        assert!(plan_changes(changes).unwrap().is_empty());
    }

    #[test]
    fn restore_reverts_latest_run_only() {
        let home = TestHome::new("restore");
        let layout = home.layout();
        let target = home.root.join(".config/app.conf");
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(&target, "original\n").unwrap();

        let first = plan_changes(vec![Change::WriteFile {
            target: target.clone(),
            contents: "first\n".to_owned(),
        }])
        .unwrap();
        apply_changes(
            &layout,
            &first,
            "20260101T000000Z",
            &mut write_key_as_plain_line,
        )
        .unwrap();
        let second = plan_changes(vec![Change::WriteFile {
            target: target.clone(),
            contents: "second\n".to_owned(),
        }])
        .unwrap();
        apply_changes(
            &layout,
            &second,
            "20260102T000000Z",
            &mut write_key_as_plain_line,
        )
        .unwrap();

        let plan = plan_restore(&layout).unwrap();
        assert!(plan.backup_dir.ends_with("20260102T000000Z"));
        execute_revert(&plan.actions).unwrap();
        finish_restore(&layout, &plan.backup_dir).unwrap();
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "first\n");
        assert!(
            find_latest_backup(&layout)
                .unwrap()
                .ends_with("20260101T000000Z")
        );
    }

    #[test]
    fn uninstall_restores_originals_and_removes_only_created_files() {
        let home = TestHome::new("uninstall");
        let layout = home.layout();
        let existing = home.root.join(".config/kdeglobals");
        let created = home
            .root
            .join(".local/share/color-schemes/WinRice.colors");
        let unrelated = home.root.join(".config/unrelated.conf");
        std::fs::create_dir_all(existing.parent().unwrap()).unwrap();
        std::fs::write(&existing, "[General]\nColorScheme=BreezeLight\n").unwrap();
        std::fs::write(&unrelated, "keep me\n").unwrap();

        let changes = vec![
            Change::SetConfigKey(ConfigKey::new(
                existing.clone(),
                &["General"],
                "ColorScheme",
                "WinRice",
            )),
            Change::WriteFile {
                target: created.clone(),
                contents: "scheme\n".to_owned(),
            },
        ];
        let pending = plan_changes(changes).unwrap();
        apply_changes(
            &layout,
            &pending,
            "20260101T000000Z",
            &mut write_key_as_plain_line,
        )
        .unwrap();
        assert!(
            std::fs::read_to_string(&existing)
                .unwrap()
                .contains("WinRice")
        );

        let actions = plan_uninstall(&layout).unwrap();
        assert_eq!(actions.len(), 2);
        execute_revert(&actions).unwrap();
        finish_uninstall(&layout).unwrap();

        assert_eq!(
            std::fs::read_to_string(&existing).unwrap(),
            "[General]\nColorScheme=BreezeLight\n"
        );
        assert!(!created.exists());
        assert_eq!(std::fs::read_to_string(&unrelated).unwrap(), "keep me\n");
        assert!(
            Ledger::load(&layout.ledger_path())
                .unwrap()
                .entries
                .is_empty()
        );
    }

    #[test]
    fn rejects_targets_outside_home() {
        let home = TestHome::new("outside");
        let pending = vec![PendingChange {
            change: Change::WriteFile {
                target: PathBuf::from("/etc/winrice.conf"),
                contents: String::new(),
            },
            diff: String::new(),
        }];
        let result = apply_changes(
            &home.layout(),
            &pending,
            "20260101T000000Z",
            &mut write_key_as_plain_line,
        );
        assert!(matches!(result, Err(CoreError::OutsideHome(_))));
    }

    #[test]
    fn empty_plan_creates_no_backup() {
        let home = TestHome::new("empty");
        let report = apply_changes(
            &home.layout(),
            &[],
            "20260101T000000Z",
            &mut write_key_as_plain_line,
        )
        .unwrap();
        assert!(report.backup_dir.is_none());
        assert!(!home.layout().backup_root().exists());
    }
}

fn prune_backups(layout: &StateLayout, ledger: &Ledger, recent_kept: usize) -> Result<(), CoreError> {
    let backup_root = layout.backup_root();
    let entries = match std::fs::read_dir(&backup_root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(io_error(&backup_root)(error)),
    };
    let mut backup_dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    backup_dirs.sort();
    let protected: BTreeSet<&Path> = ledger
        .entries
        .iter()
        .map(|entry| entry.backup_dir.as_path())
        .collect();
    let removable_count = backup_dirs.len().saturating_sub(recent_kept);
    for backup_dir in &backup_dirs[..removable_count] {
        if !protected.contains(backup_dir.as_path()) {
            std::fs::remove_dir_all(backup_dir).map_err(io_error(backup_dir))?;
        }
    }
    Ok(())
}
