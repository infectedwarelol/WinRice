use std::path::{Path, PathBuf};

const BROWSER_PROFILE_ROOTS: [&[&str]; 3] =
    [&[".config", "zen"], &[".zen"], &[".mozilla", "firefox"]];

fn parse_active_profiles(profiles_ini: &str) -> Vec<String> {
    let mut install_defaults = Vec::new();
    let mut flagged_defaults = Vec::new();
    let mut is_install_group = false;
    let mut current_path: Option<String> = None;
    let mut is_current_default = false;
    let mut flush = |path: &mut Option<String>, is_default: &mut bool| {
        if let (Some(profile_path), true) = (path.take(), *is_default) {
            flagged_defaults.push(profile_path);
        }
        *is_default = false;
    };
    for line in profiles_ini.lines().map(str::trim) {
        if line.starts_with('[') {
            flush(&mut current_path, &mut is_current_default);
            is_install_group = line.starts_with("[Install");
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match (is_install_group, key.trim()) {
            (true, "Default") => install_defaults.push(value.trim().to_owned()),
            (false, "Path") => current_path = Some(value.trim().to_owned()),
            (false, "Default") => is_current_default = value.trim() == "1",
            _ => {}
        }
    }
    flush(&mut current_path, &mut is_current_default);
    let mut active = if install_defaults.is_empty() {
        flagged_defaults
    } else {
        install_defaults
    };
    active.sort();
    active.dedup();
    active
}

pub fn find_browser_profiles(home: &Path) -> Vec<PathBuf> {
    let mut profiles = Vec::new();
    for segments in BROWSER_PROFILE_ROOTS {
        let root: PathBuf = segments
            .iter()
            .fold(home.to_path_buf(), |path, segment| path.join(segment));
        let Ok(contents) = std::fs::read_to_string(root.join("profiles.ini")) else {
            continue;
        };
        for relative in parse_active_profiles(&contents) {
            let profile = root.join(&relative);
            if profile.is_dir() {
                profiles.push(profile);
            }
        }
    }
    profiles
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_install_default_profile() {
        let ini = "[Profile0]\nName=a\nPath=one.release\n\n[Install123]\nDefault=one.release\nLocked=1\n\n[Profile1]\nName=b\nPath=two.default\nDefault=1\n";
        assert_eq!(parse_active_profiles(ini), vec!["one.release".to_owned()]);
    }

    #[test]
    fn falls_back_to_flagged_default_profile() {
        let ini = "[Profile0]\nPath=one\n\n[Profile1]\nPath=two\nDefault=1\n";
        assert_eq!(parse_active_profiles(ini), vec!["two".to_owned()]);
    }

    #[test]
    fn returns_nothing_without_profiles() {
        assert!(parse_active_profiles("[General]\nVersion=2\n").is_empty());
    }
}
