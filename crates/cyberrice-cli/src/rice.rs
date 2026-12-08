use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use cyberrice_core::change::{read_config_value, read_optional};
use cyberrice_core::{Change, ConfigKey, Palette, PendingChange, plan_changes};
use cyberrice_theme_gen::{BaseDir, PRIMARY_WALLPAPER, generate_all, wallpaper_file_name};

use crate::browser::find_browser_profiles;
use crate::environment::{UserPaths, has_executable, run_checked};

pub const LOOK_AND_FEEL_ID: &str = "org.cyberrice.desktop";
const FALLBACK_COLOR_SCHEME: &str = "BreezeLight";
const SDDM_SYSTEM_THEMES: &str = "/usr/share/sddm/themes";
const SDDM_SYSTEM_CONFIG: &str = "/etc/sddm.conf.d/cyberrice.conf";

const STATIC_ASSETS: [(&str, &str); 5] = [
    (
        "plasma/look-and-feel/org.cyberrice.desktop/metadata.json",
        include_str!("../../../assets/look-and-feel/org.cyberrice.desktop/metadata.json"),
    ),
    (
        "plasma/look-and-feel/org.cyberrice.desktop/contents/defaults",
        include_str!("../../../assets/look-and-feel/org.cyberrice.desktop/contents/defaults"),
    ),
    (
        "plasma/look-and-feel/org.cyberrice.desktop/contents/layouts/org.kde.plasma.desktop-layout.js",
        include_str!(
            "../../../assets/look-and-feel/org.cyberrice.desktop/contents/layouts/org.kde.plasma.desktop-layout.js"
        ),
    ),
    (
        "{id}/sddm/{id}/Main.qml",
        include_str!("../../../assets/sddm/cyberrice/Main.qml"),
    ),
    (
        "{id}/sddm/{id}/metadata.desktop",
        include_str!("../../../assets/sddm/cyberrice/metadata.desktop"),
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostAction {
    ApplyLookAndFeel,
    ApplyColorScheme { is_already_selected: bool },
    ApplyWallpaper,
    ReconfigureKwin,
    RestartPlasmaShell,
}

impl PostAction {
    pub fn describe(&self, palette: &Palette, paths: &UserPaths) -> String {
        match self {
            PostAction::ApplyLookAndFeel => {
                format!("plasma-apply-lookandfeel --apply {LOOK_AND_FEEL_ID} --resetLayout")
            }
            PostAction::ApplyColorScheme { .. } => {
                format!("plasma-apply-colorscheme {}", palette.meta.name)
            }
            PostAction::ApplyWallpaper => {
                format!(
                    "plasma-apply-wallpaperimage {}",
                    primary_wallpaper(palette, paths).display()
                )
            }
            PostAction::ReconfigureKwin => "qdbus6 org.kde.KWin /KWin reconfigure".to_owned(),
            PostAction::RestartPlasmaShell => {
                "systemctl --user restart plasma-plasmashell.service".to_owned()
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct RicePlan {
    pub pending: Vec<PendingChange>,
    pub post_actions: Vec<PostAction>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PlanOptions {
    pub should_reset_layout: bool,
}

struct ConfigFiles {
    kdeglobals: PathBuf,
    kcminputrc: PathBuf,
    kwinrc: PathBuf,
    konsolerc: PathBuf,
    kscreenlockerrc: PathBuf,
    kvantum: PathBuf,
    plasmarc: PathBuf,
    plasmashellrc: PathBuf,
    applets: PathBuf,
}

impl ConfigFiles {
    fn new(paths: &UserPaths) -> Self {
        let config = &paths.config;
        ConfigFiles {
            kdeglobals: config.join("kdeglobals"),
            kcminputrc: config.join("kcminputrc"),
            kwinrc: config.join("kwinrc"),
            konsolerc: config.join("konsolerc"),
            kscreenlockerrc: config.join("kscreenlockerrc"),
            kvantum: config.join("Kvantum").join("kvantum.kvconfig"),
            plasmarc: config.join("plasmarc"),
            plasmashellrc: config.join("plasmashellrc"),
            applets: config.join("plasma-org.kde.plasma.desktop-appletsrc"),
        }
    }
}

pub fn primary_wallpaper(palette: &Palette, paths: &UserPaths) -> PathBuf {
    paths
        .data
        .join("wallpapers")
        .join(wallpaper_file_name(palette, PRIMARY_WALLPAPER))
}

pub fn staged_sddm_theme(palette: &Palette, paths: &UserPaths) -> PathBuf {
    paths
        .data
        .join(&palette.meta.id)
        .join("sddm")
        .join(&palette.meta.id)
}

fn qt_font(family: &str, point_size: u8) -> String {
    format!("{family},{point_size},-1,5,400,0,0,0,0,0,0,0,0,0,0,1")
}

const CURSOR_THEME_INDEX: &str =
    include_str!("../../../assets/cursor/CyberRice-Cursor/index.theme");

const CURSOR_IMAGES: [(&[u8], &[&str]); 12] = [
    (
        include_bytes!("../../../assets/cursor/CyberRice-Cursor/cursors/default"),
        &[
            "default",
            "left_ptr",
            "arrow",
            "top_left_arrow",
            "help",
            "question_arrow",
            "whats_this",
            "context-menu",
            "copy",
            "alias",
            "dnd-move",
            "dnd-copy",
            "dnd-link",
            "dnd-none",
            "cell",
            "vertical-text",
            "zoom-in",
            "zoom-out",
            "center_ptr",
            "right_ptr",
        ],
    ),
    (
        include_bytes!("../../../assets/cursor/CyberRice-Cursor/cursors/pointer"),
        &[
            "pointer",
            "hand1",
            "hand2",
            "pointing_hand",
            "openhand",
            "closedhand",
            "grab",
            "grabbing",
            "dnd-ask",
        ],
    ),
    (
        include_bytes!("../../../assets/cursor/CyberRice-Cursor/cursors/text"),
        &["text", "xterm", "ibeam"],
    ),
    (
        include_bytes!("../../../assets/cursor/CyberRice-Cursor/cursors/crosshair"),
        &["crosshair", "cross", "tcross", "color-picker"],
    ),
    (
        include_bytes!("../../../assets/cursor/CyberRice-Cursor/cursors/wait"),
        &["wait", "watch"],
    ),
    (
        include_bytes!("../../../assets/cursor/CyberRice-Cursor/cursors/progress"),
        &["progress", "left_ptr_watch", "half-busy"],
    ),
    (
        include_bytes!("../../../assets/cursor/CyberRice-Cursor/cursors/move"),
        &["move", "fleur", "all-scroll", "size_all"],
    ),
    (
        include_bytes!("../../../assets/cursor/CyberRice-Cursor/cursors/not-allowed"),
        &[
            "not-allowed",
            "forbidden",
            "crossed_circle",
            "no-drop",
            "circle",
        ],
    ),
    (
        include_bytes!("../../../assets/cursor/CyberRice-Cursor/cursors/ew-resize"),
        &[
            "ew-resize",
            "col-resize",
            "e-resize",
            "w-resize",
            "size_hor",
            "h_double_arrow",
            "sb_h_double_arrow",
            "left_side",
            "right_side",
            "split_h",
        ],
    ),
    (
        include_bytes!("../../../assets/cursor/CyberRice-Cursor/cursors/ns-resize"),
        &[
            "ns-resize",
            "row-resize",
            "n-resize",
            "s-resize",
            "size_ver",
            "v_double_arrow",
            "sb_v_double_arrow",
            "top_side",
            "bottom_side",
            "split_v",
        ],
    ),
    (
        include_bytes!("../../../assets/cursor/CyberRice-Cursor/cursors/nwse-resize"),
        &[
            "nwse-resize",
            "nw-resize",
            "se-resize",
            "size_fdiag",
            "top_left_corner",
            "bottom_right_corner",
        ],
    ),
    (
        include_bytes!("../../../assets/cursor/CyberRice-Cursor/cursors/nesw-resize"),
        &[
            "nesw-resize",
            "ne-resize",
            "sw-resize",
            "size_bdiag",
            "top_right_corner",
            "bottom_left_corner",
        ],
    ),
];

fn cursor_changes(palette: &Palette, paths: &UserPaths) -> Vec<Change> {
    let theme_dir = paths.data.join("icons").join(&palette.theme.cursor_theme);
    let mut changes = vec![Change::WriteFile {
        target: theme_dir.join("index.theme"),
        contents: CURSOR_THEME_INDEX.to_owned(),
    }];
    for (image, names) in CURSOR_IMAGES {
        for name in names {
            changes.push(Change::WriteBinary {
                target: theme_dir.join("cursors").join(name),
                contents: image.to_vec(),
            });
        }
    }
    changes
}

fn file_changes(palette: &Palette, paths: &UserPaths) -> Result<Vec<Change>> {
    let browser_profiles = find_browser_profiles(&paths.state.home);
    let mut changes = Vec::new();
    for file in generate_all(palette)? {
        let bases: Vec<&Path> = match file.base {
            BaseDir::Config => vec![paths.config.as_path()],
            BaseDir::Data => vec![paths.data.as_path()],
            BaseDir::BrowserProfile => browser_profiles.iter().map(PathBuf::as_path).collect(),
        };
        for base in bases {
            changes.push(Change::WriteFile {
                target: base.join(&file.relative),
                contents: file.contents.clone(),
            });
        }
    }
    changes.extend(cursor_changes(palette, paths));
    for (relative, contents) in STATIC_ASSETS {
        let relative = relative.replace("{id}", &palette.meta.id);
        changes.push(Change::WriteFile {
            target: paths.data.join(Path::new(&relative)),
            contents: contents.to_owned(),
        });
    }
    Ok(changes)
}

fn config_key_changes(palette: &Palette, paths: &UserPaths, files: &ConfigFiles) -> Vec<Change> {
    let ui_font = qt_font(&palette.fonts.ui, palette.fonts.size);
    let small_font = qt_font(
        &palette.fonts.ui,
        palette.fonts.size.saturating_sub(2).max(6),
    );
    let mono_font = qt_font(&palette.fonts.mono, palette.fonts.size);
    let wallpaper_url = format!("file://{}", primary_wallpaper(palette, paths).display());
    let lock_wallpaper_groups = ["Greeter", "Wallpaper", "org.kde.image", "General"];
    let name = &palette.meta.name;
    let window_border = palette
        .colors
        .get("window_border")
        .map(|color| color.to_rgb_triplet())
        .unwrap_or_default();
    let window_border_inactive = palette
        .colors
        .get("titlebar_inactive")
        .map(|color| color.to_rgb_triplet())
        .unwrap_or_default();
    [
        ConfigKey::new(files.kdeglobals.clone(), &["KDE"], "widgetStyle", "kvantum"),
        ConfigKey::new(
            files.kdeglobals.clone(),
            &["KDE"],
            "LookAndFeelPackage",
            LOOK_AND_FEEL_ID,
        ),
        ConfigKey::new(
            files.kdeglobals.clone(),
            &["Icons"],
            "Theme",
            palette.theme.icon_theme.clone(),
        ),
        ConfigKey::new(
            files.kdeglobals.clone(),
            &["General"],
            "font",
            ui_font.clone(),
        ),
        ConfigKey::new(
            files.kdeglobals.clone(),
            &["General"],
            "menuFont",
            ui_font.clone(),
        ),
        ConfigKey::new(
            files.kdeglobals.clone(),
            &["General"],
            "toolBarFont",
            ui_font.clone(),
        ),
        ConfigKey::new(
            files.kdeglobals.clone(),
            &["General"],
            "smallestReadableFont",
            small_font,
        ),
        ConfigKey::new(files.kdeglobals.clone(), &["General"], "fixed", mono_font),
        ConfigKey::new(files.kdeglobals.clone(), &["WM"], "activeFont", ui_font),
        ConfigKey::new(
            files.kcminputrc.clone(),
            &["Mouse"],
            "cursorTheme",
            palette.theme.cursor_theme.clone(),
        ),
        ConfigKey::new(
            files.kcminputrc.clone(),
            &["Mouse"],
            "cursorSize",
            palette.theme.cursor_size.to_string(),
        ),
        ConfigKey::new(files.kwinrc.clone(), &["Plugins"], "blurEnabled", "true"),
        ConfigKey::new(
            files.kwinrc.clone(),
            &["Plugins"],
            "contrastEnabled",
            "true",
        ),
        ConfigKey::new(files.kwinrc.clone(), &["Effect-blur"], "BlurStrength", "8"),
        ConfigKey::new(files.kwinrc.clone(), &["Effect-blur"], "NoiseStrength", "2"),
        ConfigKey::new(
            files.kwinrc.clone(),
            &["Plugins"],
            "kwin4_effect_shapecornersEnabled",
            "true",
        ),
        ConfigKey::new(
            files.kwinrc.clone(),
            &["Round-Corners"],
            "Size",
            palette.shape.window_radius.to_string(),
        ),
        ConfigKey::new(
            files.kwinrc.clone(),
            &["Round-Corners"],
            "OutlineThickness",
            "1",
        ),
        ConfigKey::new(
            files.kwinrc.clone(),
            &["Round-Corners"],
            "ActiveOutlineColor",
            window_border.clone(),
        ),
        ConfigKey::new(
            files.kwinrc.clone(),
            &["Round-Corners"],
            "InactiveOutlineColor",
            window_border_inactive,
        ),
        ConfigKey::new(
            files.kwinrc.clone(),
            &["Round-Corners"],
            "ActiveOutlineAlpha",
            "255",
        ),
        ConfigKey::new(
            files.kwinrc.clone(),
            &["Round-Corners"],
            "InactiveOutlineAlpha",
            "140",
        ),
        ConfigKey::new(
            files.plasmarc.clone(),
            &["Theme"],
            "name",
            palette.meta.id.clone(),
        ),
        ConfigKey::new(files.kvantum.clone(), &["General"], "theme", name.clone()),
        ConfigKey::new(
            files.konsolerc.clone(),
            &["Desktop Entry"],
            "DefaultProfile",
            format!("{name}.profile"),
        ),
        ConfigKey::new(
            files.kscreenlockerrc.clone(),
            &["Greeter"],
            "WallpaperPlugin",
            "org.kde.image",
        ),
        ConfigKey::new(
            files.kscreenlockerrc.clone(),
            &lock_wallpaper_groups,
            "Image",
            wallpaper_url.clone(),
        ),
        ConfigKey::new(
            files.kscreenlockerrc.clone(),
            &lock_wallpaper_groups,
            "PreviewImage",
            wallpaper_url,
        ),
    ]
    .into_iter()
    .map(Change::SetConfigKey)
    .collect()
}

fn is_target_pending(pending: &[PendingChange], target: &Path) -> bool {
    pending
        .iter()
        .any(|pending_change| pending_change.change.target() == target)
}

fn external_edit(target: &Path, description: String) -> Change {
    Change::ExternalEdit {
        target: target.to_path_buf(),
        description,
    }
}

pub fn build_plan(palette: &Palette, paths: &UserPaths, options: PlanOptions) -> Result<RicePlan> {
    let files = ConfigFiles::new(paths);
    let mut changes = file_changes(palette, paths)?;
    changes.extend(config_key_changes(palette, paths, &files));
    let mut pending = plan_changes(changes)?;
    let mut post_actions = Vec::new();
    let mut external_edits = Vec::new();

    if options.should_reset_layout {
        let description = format!("plasma-apply-lookandfeel resets layout to {LOOK_AND_FEEL_ID}");
        for target in [
            &files.applets,
            &files.plasmashellrc,
            &files.plasmarc,
            &files.kdeglobals,
            &files.kwinrc,
            &files.kcminputrc,
        ] {
            external_edits.push(external_edit(target, description.clone()));
        }
        post_actions.push(PostAction::ApplyLookAndFeel);
    }

    let color_scheme_file = paths
        .data
        .join("color-schemes")
        .join(format!("{}.colors", palette.meta.name));
    let current_scheme = read_optional(&files.kdeglobals)?
        .and_then(|contents| read_config_value(&contents, &["General".to_owned()], "ColorScheme"));
    let is_scheme_selected = current_scheme.as_deref() == Some(palette.meta.name.as_str());
    if !is_scheme_selected || is_target_pending(&pending, &color_scheme_file) {
        external_edits.push(external_edit(
            &files.kdeglobals,
            format!(
                "plasma-apply-colorscheme writes {} colors",
                palette.meta.name
            ),
        ));
        post_actions.push(PostAction::ApplyColorScheme {
            is_already_selected: is_scheme_selected,
        });
    }

    let wallpaper = primary_wallpaper(palette, paths);
    let wallpaper_marker = wallpaper.display().to_string();
    let is_wallpaper_set =
        read_optional(&files.applets)?.is_some_and(|contents| contents.contains(&wallpaper_marker));
    if !is_wallpaper_set || is_target_pending(&pending, &wallpaper) {
        external_edits.push(external_edit(
            &files.applets,
            "plasma-apply-wallpaperimage sets desktop wallpaper".to_owned(),
        ));
        post_actions.push(PostAction::ApplyWallpaper);
    }

    if is_target_pending(&pending, &files.kwinrc) {
        post_actions.push(PostAction::ReconfigureKwin);
    }
    let is_shell_affected = options.should_reset_layout
        || is_target_pending(&pending, &files.kdeglobals)
        || pending.iter().any(|pending_change| {
            pending_change
                .change
                .target()
                .starts_with(paths.data.join("plasma"))
        });
    if is_shell_affected {
        post_actions.push(PostAction::RestartPlasmaShell);
    }

    pending.extend(plan_changes(external_edits)?);
    Ok(RicePlan {
        pending,
        post_actions,
    })
}

pub fn write_config_key(config_key: &ConfigKey) -> Result<(), String> {
    let mut arguments: Vec<String> =
        vec!["--file".to_owned(), config_key.file.display().to_string()];
    for group in &config_key.groups {
        arguments.push("--group".to_owned());
        arguments.push(group.clone());
    }
    arguments.push("--key".to_owned());
    arguments.push(config_key.key.clone());
    arguments.push(config_key.value.clone());
    run_checked("kwriteconfig6", &arguments).map_err(|error| format!("{error:#}"))
}

fn run_if_available(program: &str, arguments: &[&str]) -> Result<()> {
    if !has_executable(program) {
        tracing::warn!(program, "skipped, command not found");
        return Ok(());
    }
    run_checked(program, arguments)
}

pub fn run_post_actions(
    palette: &Palette,
    paths: &UserPaths,
    actions: &[PostAction],
) -> Result<()> {
    let wallpaper = primary_wallpaper(palette, paths);
    let wallpaper_argument = wallpaper.display().to_string();
    for action in actions {
        tracing::info!("{}", action.describe(palette, paths));
        match action {
            PostAction::ApplyLookAndFeel => run_if_available(
                "plasma-apply-lookandfeel",
                &["--apply", LOOK_AND_FEEL_ID, "--resetLayout"],
            )?,
            PostAction::ApplyColorScheme {
                is_already_selected,
            } => {
                if *is_already_selected {
                    run_if_available("plasma-apply-colorscheme", &[FALLBACK_COLOR_SCHEME])?;
                }
                run_if_available("plasma-apply-colorscheme", &[palette.meta.name.as_str()])?;
            }
            PostAction::ApplyWallpaper => run_if_available(
                "plasma-apply-wallpaperimage",
                &[wallpaper_argument.as_str()],
            )?,
            PostAction::ReconfigureKwin => {
                run_if_available("qdbus6", &["org.kde.KWin", "/KWin", "reconfigure"])?
            }
            PostAction::RestartPlasmaShell => {
                run_checked(
                    "systemctl",
                    ["--user", "restart", "plasma-plasmashell.service"],
                )
                .context("cannot restart plasmashell")?;
            }
        }
    }
    Ok(())
}

pub fn sddm_install_hint(palette: &Palette, paths: &UserPaths) -> Vec<String> {
    let staged = staged_sddm_theme(palette, paths);
    vec![
        format!(
            "sudo cp -rT {} {SDDM_SYSTEM_THEMES}/{}",
            staged.display(),
            palette.meta.id
        ),
        format!(
            "printf '[Theme]\\nCurrent={}\\n' | sudo tee {SDDM_SYSTEM_CONFIG}",
            palette.meta.id
        ),
    ]
}

pub fn every_target(plan: &RicePlan, palette: &Palette, paths: &UserPaths) -> Result<Vec<PathBuf>> {
    let files = ConfigFiles::new(paths);
    let mut targets: Vec<PathBuf> = file_changes(palette, paths)?
        .iter()
        .chain(config_key_changes(palette, paths, &files).iter())
        .map(|change| change.target().to_path_buf())
        .chain(
            plan.pending
                .iter()
                .map(|pending_change| pending_change.change.target().to_path_buf()),
        )
        .chain([files.applets, files.plasmashellrc, files.plasmarc])
        .collect();
    targets.sort();
    targets.dedup();
    Ok(targets)
}
