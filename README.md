# CyberRice

Y2K cybercore meets Frutiger Aero on KDE Plasma 6 (Wayland). Sky-blue glass, aqua orbs, monospace data labels, and a floating top bar plus centered dock in the spirit of Noctalia, all built on stock Plasma.

Every color comes from `palette.toml`. The Rust installer renders the Plasma color scheme, Kvantum theme, Konsole profile, GTK colors, SDDM theme config, wallpapers, and a palette JSON from it, backs up everything it touches, and can undo itself.

## Screenshots

_Coming soon._

## Requirements

- Arch Linux, x86_64
- KDE Plasma 6 in a Wayland session
- Rust stable (edition 2024) through rustup
- `yay` for the AUR cursor theme

`cyberrice install` installs these packages if they are missing:

- pacman: `plasma-desktop plasma-workspace kconfig kwin kvantum konsole qt6-tools sddm papirus-icon-theme inter-font ttf-jetbrains-mono ttf-mplus-nerd ttf-sharetech-mono-nerd fastfetch fish`
- AUR: `kwin-effect-rounded-corners-git` (rounded window corners and the thin bright window outline)

## Install

```bash
cargo build --release
./target/release/cyberrice doctor
./target/release/cyberrice install --dry-run
./target/release/cyberrice install
```

Add `--reset-layout` to `install` to replace your panels with the CyberRice layout (top bar and dock). Without it your panels stay as they are. Add `--skip-packages` to skip pacman and yay.

The login theme needs root, so `install` stages it in `~/.local/share/cyberrice/sddm/cyberrice` and prints the two `sudo` commands that copy it into place.

## Usage

| Command | What it does |
| --- | --- |
| `cyberrice doctor` | Checks Plasma 6, Wayland, `kwriteconfig6`, `plasma-apply-colorscheme`, packages, and write access. Exits nonzero on fatal problems. |
| `cyberrice install` | Installs missing packages, then runs `apply`. |
| `cyberrice apply` | Writes every generated file and setting. Running it again changes nothing. |
| `cyberrice backup` | Snapshots every file CyberRice manages without changing anything. |
| `cyberrice restore` | Reverts the most recent backup. |
| `cyberrice uninstall` | Puts back the original files and removes only files CyberRice created. |

Every write command accepts `--dry-run`, which prints a unified diff and the follow-up commands without touching anything. `--palette <file>` picks another palette. Without it, `~/.config/cyberrice/palette.toml` is used if it exists, otherwise the built-in palette.

Backups go to `~/.local/share/cyberrice/backup/<timestamp>/` with a `manifest.toml`. `~/.local/share/cyberrice/ledger.toml` records which files existed before the first install, so `uninstall` never deletes anything it did not create.

GTK apps pick up the colors through Plasma's own `colors.css`. CyberRice also writes `gtk-3.0/cyberrice.css` and `gtk-4.0/cyberrice.css` with libadwaita color names, but never edits your `gtk.css`. To use them, add `@import 'cyberrice.css';` to it yourself.

Run `apply` and `install` from inside a Plasma session. Other sessions can set `XDG_CONFIG_HOME` to their own folder, and CyberRice would write there instead.

## What gets themed

- Plasma: color scheme, Kvantum widget style, the `cyberrice` Plasma Style (translucent aqua bar), the global theme (top bar and dock), lock screen wallpaper.
- Windows: blue title bars through the color scheme header colors, rounded corners and a thin ice-blue outline through the rounded corners KWin effect.
- Cursor: `CyberRice-Cursor`. Its default and pointer images are the hand cursor from sammwy.com. The text, wait, progress, crosshair, move, not-allowed, and resize cursors are original drawings in the same style. `XCURSOR_THEME` and `XCURSOR_SIZE` are set in `~/.config/environment.d` for XWayland apps.
- Konsole: dark-blue glass profile with cyan and magenta accents.
- fish: a prompt with a `──` divider line, the time, the current folder, and a `❯` on the next line.
- fastfetch: a glossy orb logo, an info block beside it, and a row of palette-colored dots.
- Zen and Firefox: `userChrome.css`, `userContent.css`, and `user.js` in every active profile, with rounded glossy tabs and a highlighted active tab.

## Fonts

The design values come from sammwy.com. Its fonts map to Arch packages like this:

- M PLUS Rounded 1c → `M+1 Nerd Font` (`ttf-mplus-nerd`). The rounded cut isn't packaged, so the regular M+ is the closest match.
- Share Tech Mono → `ShureTechMono Nerd Font` (`ttf-sharetech-mono-nerd`).
- Audiowide and DotGothic16 have no package and aren't used.

## Palette keys

| Key | Use |
| --- | --- |
| `background`, `surface`, `surface_alt` | Window, view, and alternate backgrounds |
| `glass`, `glass_edge` | Translucent glass fill and its bright highlight edge |
| `sky_top`, `sky_bottom`, `water` | Wallpaper and login gradients |
| `accent`, `accent_bright`, `accent_deep` | Selection, glow, and pressed states |
| `aero_green`, `lime` | Positive accents and terminal bright green |
| `text`, `text_muted`, `text_on_accent` | Text on light surfaces and on the accent |
| `visited`, `positive`, `neutral`, `negative` | Link and status colors |
| `shadow` | Soft drop shadows |
| `ink` | Deep navy taken from sammwy.com, used for outlines and dark ends of gradients |
| `ice` | Pale aqua highlight for focus rings and the active-tab glow |
| `pink` | Magenta accent for bright ANSI magenta and visited links in headers |
| `browser_accent` | Browser accent and the main blue of the browser background |
| `browser_surface` | Browser URL bar and menu background |
| `browser_sidebar` | Browser sidebar and secondary panels |
| `browser_tab_active` | Active tab fill |
| `browser_text` | Text on browser glass surfaces |
| `terminal_background`, `terminal_background_alt` | Konsole background (its alpha sets the opacity) and intense background |
| `terminal_text`, `terminal_muted` | Terminal foreground and faint text |
| `terminal_cursor` | Konsole cursor color |
| `terminal_cyan`, `terminal_magenta`, `terminal_green`, `terminal_yellow`, `terminal_red` | ANSI accents, also used by the prompt and fastfetch |
| `bar_background` | Top bar and dock fill |
| `bar_pill`, `bar_pill_edge` | Pill fill and bar outline |
| `bar_text` | Text and icons on the bar |
| `titlebar_active`, `titlebar_inactive`, `titlebar_text` | Window title bar colors |
| `window_border` | Thin outline around the active window |

`[shape]` sets `radius` (panels and menus), `pill_radius`, `window_radius` (windows and bar corners), and `bar_height`.

## Customizing

Edit a copy of `palette.toml` at `~/.config/cyberrice/palette.toml` and run `cyberrice apply`. The palette is checked on load: every text color must meet WCAG AA (4.5:1) against its background, or the apply stops with the failing pair.

To regenerate the assets without installing:

```bash
cargo run -p cyberrice-theme-gen -- palette.toml out/
```

## Layout

```
crates/cyberrice-core       palette model, template rendering, diffs, backup and restore
crates/cyberrice-theme-gen  palette to Plasma, Kvantum, Konsole, GTK, SDDM, wallpapers, JSON
crates/cyberrice-cli        the cyberrice binary
assets/look-and-feel        org.cyberrice.desktop global theme package
assets/sddm/cyberrice       SDDM login theme
assets/wallpapers           generated SVG wallpapers
palette.toml                single source of truth for colors, fonts, and theme names
```

## Uninstall

```bash
cyberrice uninstall --dry-run
cyberrice uninstall
sudo rm -r /usr/share/sddm/themes/cyberrice /etc/sddm.conf.d/cyberrice.conf
```

Log out and back in afterward so every Plasma component reloads.

## Dependencies

Beyond the standard set (clap, serde, toml, minijinja, thiserror, anyhow, dirs, tracing, tracing-subscriber):

- `similar`: produces the unified diffs printed by `--dry-run`.
- `serde_json`: writes the palette JSON for scripts and widgets.

## License

MIT
