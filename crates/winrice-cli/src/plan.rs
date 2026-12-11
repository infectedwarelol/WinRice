use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use winrice_core::change::{read_config_value, read_optional};
use winrice_core::{Change, ConfigKey, Mode, Palette, PendingChange};
use winrice_theme_gen::{Contents, KONSOLE_PROFILE, ThemeGenerator, ThemeInputs, cursor};
use winrice_wallpaper::{file_name, generate_wallpapers};

use crate::paths::UserPaths;
use crate::system::capture_output;

pub const LOOK_AND_FEEL_ID: &str = "org.winrice.desktop";
const COLOR_SCHEME_TAG: &str = "apply color scheme";
const LAYOUT_TAG: &str = "reset Plasma layout";
const STYLESHEET_PREFERENCE: &str =
    "user_pref(\"toolkit.legacyUserProfileCustomizations.stylesheets\", true);";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Apply,
    Install,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostAction {
    ApplyLookAndFeel,
    ApplyColorScheme { mode: Mode, needs_refresh: bool },
    ApplyCursor,
    ReloadUserUnits,
    RestartPlasmaHint,
    ReconfigureKWin,
}

impl PostAction {
    pub fn describe(&self) -> String {
        match self {
            PostAction::ApplyLookAndFeel => {
                format!("plasma-apply-lookandfeel --apply {LOOK_AND_FEEL_ID} --resetLayout")
            }
            PostAction::ApplyColorScheme { mode, .. } => {
                format!("plasma-apply-colorscheme {}", color_scheme_name(*mode))
            }
            PostAction::ApplyCursor => format!("plasma-apply-cursortheme {}", cursor::THEME_NAME),
            PostAction::ReloadUserUnits => {
                "systemctl --user daemon-reload and enable winrice-tick.timer".to_owned()
            }
            PostAction::RestartPlasmaHint => {
                "restart plasmashell to load updated widgets".to_owned()
            }
            PostAction::ReconfigureKWin => "reconfigure KWin to load window rules".to_owned(),
        }
    }
}

pub fn color_scheme_name(mode: Mode) -> String {
    format!("WinRice{}", mode.title())
}

fn change_for_bytes(target: PathBuf, bytes: Vec<u8>) -> Change {
    match String::from_utf8(bytes) {
        Ok(contents) => Change::WriteFile { target, contents },
        Err(error) => Change::WriteBinary {
            target,
            contents: error.into_bytes(),
        },
    }
}

fn collect_files(root: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let entries = std::fs::read_dir(&directory)
            .with_context(|| format!("cannot read {}", directory.display()))?;
        for entry in entries {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.is_file() {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

fn copy_tree(source: &Path, destination: &Path, changes: &mut Vec<Change>) -> Result<()> {
    for file in collect_files(source)? {
        let relative = file.strip_prefix(source)?;
        let bytes =
            std::fs::read(&file).with_context(|| format!("cannot read {}", file.display()))?;
        changes.push(change_for_bytes(destination.join(relative), bytes));
    }
    Ok(())
}

fn shared_qml(paths: &UserPaths, theme_qml: &str) -> Result<Vec<(PathBuf, Vec<u8>)>> {
    let shared = paths.assets().join("plasma").join("shared");
    let mut files = vec![(
        PathBuf::from("WinTheme.qml"),
        theme_qml.as_bytes().to_vec(),
    )];
    for file in collect_files(&shared)? {
        let relative = file.strip_prefix(&shared)?.to_path_buf();
        files.push((relative, std::fs::read(&file)?));
    }
    Ok(files)
}

fn plasma_changes(paths: &UserPaths, theme_qml: &str, changes: &mut Vec<Change>) -> Result<()> {
    let shared = shared_qml(paths, theme_qml)?;
    let plasmoid_source = paths.assets().join("plasma").join("plasmoids");
    let mut plasmoid_ids: Vec<PathBuf> = std::fs::read_dir(&plasmoid_source)
        .with_context(|| format!("cannot read {}", plasmoid_source.display()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    plasmoid_ids.sort();
    for source in plasmoid_ids {
        let Some(id) = source.file_name() else {
            continue;
        };
        let destination = paths.plasmoids().join(id);
        copy_tree(&source, &destination, changes)?;
        let ui = destination.join("contents").join("ui");
        for (relative, bytes) in &shared {
            changes.push(change_for_bytes(ui.join(relative), bytes.clone()));
        }
    }
    let look_and_feel_source = paths
        .assets()
        .join("plasma")
        .join("look-and-feel")
        .join(LOOK_AND_FEEL_ID);
    let look_and_feel_destination = paths.look_and_feel().join(LOOK_AND_FEEL_ID);
    copy_tree(&look_and_feel_source, &look_and_feel_destination, changes)?;
    copy_tree(
        &paths.assets().join("plasma").join("desktoptheme"),
        &paths.data.join("plasma").join("desktoptheme"),
        changes,
    )?;
    copy_tree(
        &paths.assets().join("wallpapers"),
        &paths.wallpapers(),
        changes,
    )?;
    copy_tree(
        &paths.assets().join("systemd-user"),
        &paths.config.join("systemd").join("user"),
        changes,
    )?;
    copy_tree(
        &paths.assets().join("ghostty"),
        &paths.config_file("ghostty"),
        changes,
    )?;
    copy_tree(
        &paths.assets().join("aurorae"),
        &paths.data.join("aurorae").join("themes"),
        changes,
    )?;
    copy_tree(
        &paths.assets().join("applications"),
        &paths.data.join("applications"),
        changes,
    )?;
    let splash = look_and_feel_destination.join("contents").join("splash");
    for (relative, bytes) in &shared {
        changes.push(change_for_bytes(splash.join(relative), bytes.clone()));
    }
    Ok(())
}

fn browser_profiles(paths: &UserPaths) -> Vec<PathBuf> {
    let roots = [
        paths.home.join(".zen"),
        paths.home.join(".mozilla").join("firefox"),
        paths.config.join("zen"),
        paths.config.join("mozilla").join("firefox"),
    ];
    let mut profiles: Vec<PathBuf> = roots
        .iter()
        .filter_map(|root| std::fs::read_dir(root).ok())
        .flat_map(|entries| entries.filter_map(Result::ok).map(|entry| entry.path()))
        .filter(|path| path.join("prefs.js").is_file())
        .collect();
    profiles.sort();
    profiles.dedup();
    profiles
}

fn merged_user_js(existing: Option<String>) -> Option<String> {
    let existing = existing.unwrap_or_default();
    if existing
        .lines()
        .any(|line| line.trim() == STYLESHEET_PREFERENCE)
    {
        return None;
    }
    let mut merged = existing;
    if !merged.is_empty() && !merged.ends_with('\n') {
        merged.push('\n');
    }
    merged.push_str(STYLESHEET_PREFERENCE);
    merged.push('\n');
    Some(merged)
}

fn browser_changes(
    paths: &UserPaths,
    generator: &ThemeGenerator,
    inputs: &ThemeInputs<'_>,
    changes: &mut Vec<Change>,
) -> Result<()> {
    let theme = generator.render_browser_theme(inputs)?;
    for profile in browser_profiles(paths) {
        let chrome = profile.join("chrome");
        changes.push(Change::WriteFile {
            target: chrome.join("userChrome.css"),
            contents: theme.user_chrome.clone(),
        });
        changes.push(Change::WriteFile {
            target: chrome.join("userContent.css"),
            contents: theme.user_content.clone(),
        });
        let user_js = profile.join("user.js");
        if let Some(contents) = merged_user_js(read_optional(&user_js)?) {
            changes.push(Change::WriteFile {
                target: user_js,
                contents,
            });
        }
    }
    Ok(())
}

fn effective_value(file: &Path, groups: &[String], key: &str) -> Result<Option<String>> {
    if let Some(value) =
        read_optional(file)?.and_then(|contents| read_config_value(&contents, groups, key))
    {
        return Ok(Some(value));
    }
    let is_in_config_dir = file.parent() == dirs::config_dir().as_deref();
    let file_name = if is_in_config_dir {
        file.file_name().and_then(|name| name.to_str())
    } else {
        file.to_str()
    };
    let Some(file_name) = file_name else {
        return Ok(None);
    };
    let mut arguments = vec!["--file".to_owned(), file_name.to_owned()];
    for group in groups {
        arguments.push("--group".to_owned());
        arguments.push(group.clone());
    }
    arguments.push("--key".to_owned());
    arguments.push(key.to_owned());
    Ok(capture_output("kreadconfig6", &arguments)
        .map(|output| output.trim_end_matches('\n').to_owned())
        .filter(|value| !value.is_empty()))
}

fn current_key(file: &Path, groups: &[&str], key: &str) -> Result<Option<String>> {
    let groups: Vec<String> = groups.iter().map(|group| (*group).to_owned()).collect();
    effective_value(file, &groups, key)
}

pub fn drop_effective_matches(pending: Vec<PendingChange>) -> Result<Vec<PendingChange>> {
    let mut kept = Vec::with_capacity(pending.len());
    for item in pending {
        if let Change::SetConfigKey(config_key) = &item.change {
            let current = effective_value(&config_key.file, &config_key.groups, &config_key.key)?;
            if current.as_deref() == Some(config_key.value.as_str()) {
                continue;
            }
        }
        kept.push(item);
    }
    Ok(kept)
}

const ICON_THEME: &str = "Windows 7 Aero";

fn font_spec(family: &str, size: u32, weight: u32) -> String {
    format!("{family},{size},-1,5,{weight},0,0,0,0,0,0,0,0,0,0,1")
}

const TITLEBAR_RULE_ID: &str = "winrice-titlebars";
const TITLEBAR_EXEMPT_CLASSES: &str = "^(?!(com\\.mitchellh\\.ghostty|org\\.kde\\.konsole|konsole|org\\.kde\\.dolphin|dolphin|org\\.gnome\\.nautilus|nautilus)$).*";

const AZERTY_NUMBER_ROW: [&str; 9] = ["&", "É", "\"", "'", "(", "-", "È", "_", "Ç"];

fn config_changes(
    paths: &UserPaths,
    palette: &Palette,
    mode: Mode,
    changes: &mut Vec<Change>,
) -> Result<()> {
    let kdeglobals = paths.config_file("kdeglobals");
    let fonts = &palette.fonts;
    let keys = [
        ConfigKey::new(kdeglobals.clone(), &["KDE"], "widgetStyle", "kvantum"),
        ConfigKey::new(
            kdeglobals.clone(),
            &["General"],
            "font",
            font_spec(&fonts.ui, 10, 400),
        ),
        ConfigKey::new(
            kdeglobals.clone(),
            &["General"],
            "menuFont",
            font_spec(&fonts.ui, 10, 400),
        ),
        ConfigKey::new(
            kdeglobals.clone(),
            &["General"],
            "toolBarFont",
            font_spec(&fonts.ui, 10, 400),
        ),
        ConfigKey::new(
            kdeglobals.clone(),
            &["General"],
            "smallestReadableFont",
            font_spec(&fonts.ui, 8, 400),
        ),
        ConfigKey::new(
            kdeglobals.clone(),
            &["General"],
            "fixed",
            font_spec(&fonts.mono, 10, 400),
        ),
        ConfigKey::new(
            kdeglobals.clone(),
            &["WM"],
            "activeFont",
            font_spec(&fonts.ui, 10, 600),
        ),
        ConfigKey::new(
            paths.config_file("Kvantum").join("kvantum.kvconfig"),
            &["General"],
            "theme",
            color_scheme_name(mode),
        ),
        ConfigKey::new(kdeglobals.clone(), &["Icons"], "Theme", ICON_THEME),
        ConfigKey::new(
            paths.config_file("gtk-3.0").join("settings.ini"),
            &["Settings"],
            "gtk-icon-theme-name",
            ICON_THEME,
        ),
        ConfigKey::new(
            paths.config_file("gtk-3.0").join("settings.ini"),
            &["Settings"],
            "gtk-application-prefer-dark-theme",
            if mode == Mode::Dark { "true" } else { "false" },
        ),
        ConfigKey::new(
            paths.config_file("gtk-3.0").join("settings.ini"),
            &["Settings"],
            "gtk-cursor-theme-size",
            winrice_theme_gen::CURSOR_SIZE.to_string(),
        ),
        ConfigKey::new(
            paths.config_file("gtk-4.0").join("settings.ini"),
            &["Settings"],
            "gtk-icon-theme-name",
            ICON_THEME,
        ),
        ConfigKey::new(
            paths.config_file("gtk-4.0").join("settings.ini"),
            &["Settings"],
            "gtk-application-prefer-dark-theme",
            if mode == Mode::Dark { "true" } else { "false" },
        ),
        ConfigKey::new(
            paths.config_file("gtk-4.0").join("settings.ini"),
            &["Settings"],
            "gtk-cursor-theme-size",
            winrice_theme_gen::CURSOR_SIZE.to_string(),
        ),
        ConfigKey::new(
            kdeglobals.clone(),
            &["General"],
            "TerminalApplication",
            "ghostty",
        ),
        ConfigKey::new(
            kdeglobals.clone(),
            &["General"],
            "TerminalService",
            "com.mitchellh.ghostty.desktop",
        ),
        ConfigKey::new(
            paths.config_file("kwinrc"),
            &["org.kde.kdecoration2"],
            "ButtonsOnLeft",
            "",
        ),
        ConfigKey::new(
            paths.config_file("kwinrc"),
            &["org.kde.kdecoration2"],
            "ButtonsOnRight",
            "IAX",
        ),
        ConfigKey::new(
            paths.config_file("kwinrc"),
            &["org.kde.kdecoration2"],
            "library",
            "org.kde.kwin.aurorae",
        ),
        ConfigKey::new(
            paths.config_file("kwinrc"),
            &["org.kde.kdecoration2"],
            "theme",
            "__aurorae__svg__WinRice",
        ),
        ConfigKey::new(
            paths.config_file("kwinrulesrc"),
            &["General"],
            "count",
            "1",
        ),
        ConfigKey::new(
            paths.config_file("kwinrulesrc"),
            &["General"],
            "rules",
            TITLEBAR_RULE_ID,
        ),
        ConfigKey::new(
            paths.config_file("kwinrulesrc"),
            &[TITLEBAR_RULE_ID],
            "Description",
            "WinRice glass title bar only on terminals and file managers",
        ),
        ConfigKey::new(
            paths.config_file("kwinrulesrc"),
            &[TITLEBAR_RULE_ID],
            "noborder",
            "true",
        ),
        ConfigKey::new(
            paths.config_file("kwinrulesrc"),
            &[TITLEBAR_RULE_ID],
            "noborderrule",
            "2",
        ),
        ConfigKey::new(
            paths.config_file("kwinrulesrc"),
            &[TITLEBAR_RULE_ID],
            "types",
            "1",
        ),
        ConfigKey::new(
            paths.config_file("kwinrulesrc"),
            &[TITLEBAR_RULE_ID],
            "wmclass",
            TITLEBAR_EXEMPT_CLASSES,
        ),
        ConfigKey::new(
            paths.config_file("kwinrulesrc"),
            &[TITLEBAR_RULE_ID],
            "wmclasscomplete",
            "false",
        ),
        ConfigKey::new(
            paths.config_file("kwinrulesrc"),
            &[TITLEBAR_RULE_ID],
            "wmclassmatch",
            "3",
        ),
        ConfigKey::new(
            paths.config_file("kwinrc"),
            &["Plugins"],
            "blurEnabled",
            "true",
        ),
        ConfigKey::new(
            paths.config_file("kwinrc"),
            &["Plugins"],
            "kwin4_effect_shapecornersEnabled",
            "false",
        ),
        ConfigKey::new(
            paths.config_file("baloofilerc"),
            &["General"],
            "only basic indexing",
            "true",
        ),
        ConfigKey::new(
            paths.config_file("plasmarc"),
            &["Theme"],
            "name",
            "winrice",
        ),
        ConfigKey::new(
            paths.config_file("konsolerc"),
            &["Desktop Entry"],
            "DefaultProfile",
            KONSOLE_PROFILE,
        ),
        ConfigKey::new(
            paths.config_file("kcminputrc"),
            &["Mouse"],
            "cursorSize",
            winrice_theme_gen::CURSOR_SIZE.to_string(),
        ),
        ConfigKey::new(
            paths.config_file("ksplashrc"),
            &["KSplash"],
            "Theme",
            LOOK_AND_FEEL_ID,
        ),
        ConfigKey::new(
            paths.config_file("ksplashrc"),
            &["KSplash"],
            "Engine",
            "KSplashQML",
        ),
        ConfigKey::new(
            paths.config_file("kscreenlockerrc"),
            &["Greeter", "Wallpaper", "org.kde.image", "General"],
            "Image",
            format!(
                "file://{}",
                paths.wallpapers().join(file_name(Mode::Light, 0)).display()
            ),
        ),
    ];
    changes.extend(keys.into_iter().map(Change::SetConfigKey));
    let kglobalshortcutsrc = paths.config_file("kglobalshortcutsrc");
    changes.push(Change::SetConfigKey(ConfigKey::new(
        kglobalshortcutsrc.clone(),
        &["services", "org.kde.spectacle.desktop"],
        "_launch",
        "Print",
    )));
    changes.push(Change::SetConfigKey(ConfigKey::new(
        kglobalshortcutsrc.clone(),
        &["services", "org.kde.spectacle.desktop"],
        "RectangularRegionScreenShot",
        "Meta+Shift+S",
    )));
    changes.push(Change::SetConfigKey(ConfigKey::new(
        kglobalshortcutsrc.clone(),
        &["services", "clip-save.desktop"],
        "_launch",
        "Alt+0\tAlt+À",
    )));
    for (slot, azerty_key) in AZERTY_NUMBER_ROW.iter().enumerate() {
        let entry = slot + 1;
        changes.push(Change::SetConfigKey(ConfigKey::new(
            kglobalshortcutsrc.clone(),
            &["plasmashell"],
            &format!("activate task manager entry {entry}"),
            &format!(
                "Meta+{entry}\tMeta+{azerty_key},Meta+{entry},Activate Task Manager Entry {entry}"
            ),
        )));
    }

    if current_key(&kdeglobals, &["General"], "ColorScheme")?.as_deref()
        != Some(color_scheme_name(mode).as_str())
    {
        changes.push(Change::ExternalEdit {
            target: kdeglobals,
            description: format!("{COLOR_SCHEME_TAG} {}", color_scheme_name(mode)),
        });
    }
    Ok(())
}

pub fn build_changes(
    paths: &UserPaths,
    palette: &Palette,
    mode: Mode,
    scope: Scope,
) -> Result<Vec<Change>> {
    let helper = paths.helper();
    let inputs = ThemeInputs {
        palette,
        mode,
        helper_path: &helper,
    };
    let generator = ThemeGenerator::new()?;
    let mut changes = Vec::new();

    if scope == Scope::Install {
        let executable = std::env::current_exe().context("cannot locate the running executable")?;
        if executable != helper {
            let bytes = std::fs::read(&executable)
                .with_context(|| format!("cannot read {}", executable.display()))?;
            changes.push(Change::WriteBinary {
                target: helper.clone(),
                contents: bytes,
            });
        }
        for layout_file in ["plasma-org.kde.plasma.desktop-appletsrc", "plasmashellrc"] {
            changes.push(Change::ExternalEdit {
                target: paths.config_file(layout_file),
                description: format!("{LAYOUT_TAG} with {LOOK_AND_FEEL_ID}"),
            });
        }
    }

    for file in generator.generate(&inputs)? {
        let target = paths.resolve(&file.destination);
        changes.push(match file.contents {
            Contents::Text(contents) => Change::WriteFile { target, contents },
            Contents::Binary(contents) => Change::WriteBinary { target, contents },
        });
    }
    for wallpaper in generate_wallpapers(palette) {
        changes.push(Change::WriteFile {
            target: paths.wallpapers().join(wallpaper.file_name()),
            contents: wallpaper.svg.clone(),
        });
        if wallpaper.mode == Mode::Light && wallpaper.index == 0 {
            changes.push(Change::WriteFile {
                target: paths.sddm_stage().join("background.svg"),
                contents: wallpaper.svg,
            });
        }
    }
    let theme_qml = generator.render_qml_theme(&inputs)?;
    plasma_changes(paths, &theme_qml, &mut changes)?;
    copy_tree(
        &paths.assets().join("sddm").join("winrice"),
        &paths.sddm_stage(),
        &mut changes,
    )?;
    copy_tree(
        &paths.assets().join("fastfetch"),
        &paths.config_file("fastfetch"),
        &mut changes,
    )?;
    browser_changes(paths, &generator, &inputs, &mut changes)?;
    config_changes(paths, palette, mode, &mut changes)?;
    Ok(changes)
}

pub fn post_actions(
    paths: &UserPaths,
    pending: &[PendingChange],
    mode: Mode,
    scope: Scope,
) -> Vec<PostAction> {
    let has_tagged_edit = |tag: &str| {
        pending.iter().any(|item| matches!(&item.change, Change::ExternalEdit { description, .. } if description.starts_with(tag)))
    };
    let has_target_under = |root: &Path| {
        pending
            .iter()
            .any(|item| item.change.target().starts_with(root))
    };
    let mut actions = Vec::new();
    if scope == Scope::Install {
        actions.push(PostAction::ApplyLookAndFeel);
    }
    let scheme_file = paths
        .data
        .join("color-schemes")
        .join(format!("{}.colors", color_scheme_name(mode)));
    let is_scheme_switch = has_tagged_edit(COLOR_SCHEME_TAG);
    if scope == Scope::Install || is_scheme_switch || has_target_under(&scheme_file) {
        actions.push(PostAction::ApplyColorScheme {
            mode,
            needs_refresh: scope == Scope::Install || !is_scheme_switch,
        });
    }
    if scope == Scope::Install {
        actions.push(PostAction::ApplyCursor);
    }
    if has_target_under(&paths.config.join("systemd").join("user")) {
        actions.push(PostAction::ReloadUserUnits);
    }
    if has_target_under(&paths.config_file("kwinrulesrc")) {
        actions.push(PostAction::ReconfigureKWin);
    }
    if has_target_under(&paths.plasmoids()) || has_target_under(&paths.look_and_feel()) {
        actions.push(PostAction::RestartPlasmaHint);
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_stylesheet_preference_once() {
        assert_eq!(
            merged_user_js(None).as_deref(),
            Some(format!("{STYLESHEET_PREFERENCE}\n").as_str())
        );
        let merged = merged_user_js(Some("user_pref(\"a\", 1);".to_owned())).unwrap();
        assert_eq!(
            merged,
            format!("user_pref(\"a\", 1);\n{STYLESHEET_PREFERENCE}\n")
        );
        assert!(merged_user_js(Some(merged)).is_none());
    }

    #[test]
    fn binary_assets_stay_binary() {
        assert!(matches!(
            change_for_bytes(PathBuf::from("/x"), vec![0xff, 0xfe]),
            Change::WriteBinary { .. }
        ));
        assert!(matches!(
            change_for_bytes(PathBuf::from("/x"), b"text".to_vec()),
            Change::WriteFile { .. }
        ));
    }
}
