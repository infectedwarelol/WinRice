use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use similar::TextDiff;

use crate::error::{CoreError, io_error};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigKey {
    pub file: PathBuf,
    pub groups: Vec<String>,
    pub key: String,
    pub value: String,
}

impl ConfigKey {
    pub fn new(file: PathBuf, groups: &[&str], key: &str, value: impl Into<String>) -> Self {
        ConfigKey {
            file,
            groups: groups.iter().map(|group| (*group).to_owned()).collect(),
            key: key.to_owned(),
            value: value.into(),
        }
    }

    pub fn group_header(&self) -> String {
        self.groups
            .iter()
            .map(|group| format!("[{group}]"))
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    WriteFile {
        target: PathBuf,
        contents: String,
    },
    WriteBinary {
        target: PathBuf,
        contents: Vec<u8>,
    },
    SetConfigKey(ConfigKey),
    ExternalEdit {
        target: PathBuf,
        description: String,
    },
}

impl Change {
    pub fn target(&self) -> &Path {
        match self {
            Change::WriteFile { target, .. } => target,
            Change::WriteBinary { target, .. } => target,
            Change::SetConfigKey(config_key) => &config_key.file,
            Change::ExternalEdit { target, .. } => target,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingChange {
    pub change: Change,
    pub diff: String,
}

pub fn read_optional(path: &Path) -> Result<Option<String>, CoreError> {
    match std::fs::read_to_string(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_error(path)(error)),
    }
}

pub fn read_optional_bytes(path: &Path) -> Result<Option<Vec<u8>>, CoreError> {
    match std::fs::read(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_error(path)(error)),
    }
}

pub fn read_config_value(contents: &str, groups: &[String], key: &str) -> Option<String> {
    let wanted_header: String = groups.iter().map(|group| format!("[{group}]")).collect();
    let mut is_inside_group = false;
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            is_inside_group = trimmed == wanted_header;
            continue;
        }
        if !is_inside_group {
            continue;
        }
        let Some((raw_key, raw_value)) = trimmed.split_once('=') else {
            continue;
        };
        if raw_key.trim() == key {
            return Some(raw_value.trim().to_owned());
        }
    }
    None
}

pub fn render_file_diff(target: &Path, current: Option<&str>, proposed: &str) -> String {
    let label = target.display().to_string();
    let original_label = if current.is_some() {
        label.clone()
    } else {
        "/dev/null".to_owned()
    };
    TextDiff::from_lines(current.unwrap_or_default(), proposed)
        .unified_diff()
        .context_radius(2)
        .header(&original_label, &label)
        .to_string()
}

pub fn render_key_diff(config_key: &ConfigKey, current: Option<&str>) -> String {
    let mut diff = String::new();
    let _ = writeln!(diff, "--- {}", config_key.file.display());
    let _ = writeln!(diff, "+++ {}", config_key.file.display());
    let _ = writeln!(diff, "{}", config_key.group_header());
    if let Some(previous) = current {
        let _ = writeln!(diff, "-{}={}", config_key.key, previous);
    }
    let _ = writeln!(diff, "+{}={}", config_key.key, config_key.value);
    diff
}

pub fn plan_changes(changes: Vec<Change>) -> Result<Vec<PendingChange>, CoreError> {
    let mut pending = Vec::new();
    for change in changes {
        if let Change::WriteBinary { target, contents } = &change {
            let current = read_optional_bytes(target)?;
            if current.as_deref() == Some(contents.as_slice()) {
                continue;
            }
            let diff = format!(
                "--- {}\n+++ {}\nbinary file, {} bytes\n",
                if current.is_some() {
                    target.display().to_string()
                } else {
                    "/dev/null".to_owned()
                },
                target.display(),
                contents.len()
            );
            pending.push(PendingChange { change, diff });
            continue;
        }
        let current = read_optional(change.target())?;
        let diff = match &change {
            Change::WriteBinary { .. } => continue,
            Change::WriteFile { target, contents } => {
                if current.as_deref() == Some(contents.as_str()) {
                    continue;
                }
                render_file_diff(target, current.as_deref(), contents)
            }
            Change::SetConfigKey(config_key) => {
                let current_value = current.as_deref().and_then(|contents| {
                    read_config_value(contents, &config_key.groups, &config_key.key)
                });
                if current_value.as_deref() == Some(config_key.value.as_str()) {
                    continue;
                }
                render_key_diff(config_key, current_value.as_deref())
            }
            Change::ExternalEdit {
                target,
                description,
            } => {
                format!("~~~ {}\n~ {description}\n", target.display())
            }
        };
        pending.push(PendingChange { change, diff });
    }
    Ok(pending)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_CONFIG: &str = "[General]\nColorScheme=BreezeLight\n\n[KDE]\nwidgetStyle=Breeze\n\n[Greeter][Wallpaper][org.kde.image][General]\nImage=file:///old.png\n";

    #[test]
    fn reads_flat_and_nested_groups() {
        let general = vec!["General".to_owned()];
        assert_eq!(
            read_config_value(SAMPLE_CONFIG, &general, "ColorScheme").as_deref(),
            Some("BreezeLight")
        );
        let nested: Vec<String> = ["Greeter", "Wallpaper", "org.kde.image", "General"]
            .iter()
            .map(|group| (*group).to_owned())
            .collect();
        assert_eq!(
            read_config_value(SAMPLE_CONFIG, &nested, "Image").as_deref(),
            Some("file:///old.png")
        );
        assert_eq!(
            read_config_value(SAMPLE_CONFIG, &general, "widgetStyle"),
            None
        );
    }

    #[test]
    fn file_diff_marks_removed_and_added_lines() {
        let diff = render_file_diff(
            Path::new("/home/user/file.conf"),
            Some("alpha\nbeta\n"),
            "alpha\ngamma\n",
        );
        assert!(diff.contains("--- /home/user/file.conf"));
        assert!(diff.contains("-beta"));
        assert!(diff.contains("+gamma"));
        assert!(diff.contains(" alpha"));
    }

    #[test]
    fn file_diff_for_new_file_uses_dev_null() {
        let diff = render_file_diff(Path::new("/home/user/new.conf"), None, "fresh\n");
        assert!(diff.contains("--- /dev/null"));
        assert!(diff.contains("+fresh"));
    }

    #[test]
    fn unchanged_binary_file_is_skipped() {
        let target = std::env::temp_dir().join(format!("cyberrice-binary-{}", std::process::id()));
        std::fs::write(&target, [0u8, 159, 146, 150]).unwrap();
        let unchanged = Change::WriteBinary {
            target: target.clone(),
            contents: vec![0, 159, 146, 150],
        };
        let changed = Change::WriteBinary {
            target: target.clone(),
            contents: vec![1, 2],
        };
        let pending = plan_changes(vec![unchanged, changed]).unwrap();
        std::fs::remove_file(&target).unwrap();
        assert_eq!(pending.len(), 1);
        assert!(pending[0].diff.contains("binary file, 2 bytes"));
    }

    #[test]
    fn key_diff_shows_old_and_new_value() {
        let config_key = ConfigKey::new(
            PathBuf::from("/home/user/.config/kdeglobals"),
            &["General"],
            "ColorScheme",
            "CyberRice",
        );
        let diff = render_key_diff(&config_key, Some("BreezeLight"));
        assert!(diff.contains("[General]"));
        assert!(diff.contains("-ColorScheme=BreezeLight"));
        assert!(diff.contains("+ColorScheme=CyberRice"));
    }
}
