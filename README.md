# CyberRice

Created by [@infectedwarelol](https://github.com/infectedwarelol).

CyberRice is a Y2K cybercore and Frutiger Aero rice for KDE Plasma 6 on Arch Linux. It's all glossy aqua bubbles, glassy panels and Windows 7 Aero icons. It has a light underwater mode and a dark neon mode, and it can switch between them at sunrise and sunset. One file, `palette.toml`, holds every color, and a small Rust tool turns it into themes for Plasma, Kvantum, GTK, Konsole, Ghostty, fastfetch, fish, Firefox, the cursor, the wallpapers and the login screen.

## Install

Clone the repo, build it, then run the installer as your normal user. It asks for sudo when it needs packages.

```bash
git clone https://github.com/infectedwarelol/CyberRice.git ~/CyberRice
cd ~/CyberRice
cargo build --release
./target/release/cyberrice install
```

The installer:

- installs Plasma's companions (Kvantum, Konsole, Ghostty, fastfetch, qt6-svg) and the Inter, Noto Sans CJK and JetBrains Mono fonts
- backs up every file it is about to touch to `~/.local/share/cyberrice/backup`
- writes the color schemes, Kvantum themes, GTK colors, terminal themes, fastfetch, fish prompt, Firefox styles and cursor
- draws 4 wallpapers per mode and rotates them every 30 minutes
- installs the `org.cyberrice.desktop` Look-and-Feel with its splash screen, panels and widgets
- copies itself to `~/.local/bin/cyberrice` and starts a systemd timer that keeps the mode and wallpaper up to date
- stages the SDDM login theme (enabling it needs root, see below)

The Windows 7 Aero icons come from AeroThemePlasma. Install them from the AUR:

```bash
yay -S aerothemeplasma-icons-git
```

Or copy `Windows 7 Aero` from [aerothemeplasma-icons](https://gitgud.io/aeroshell/atp/aerothemeplasma-icons) into `~/.local/share/icons`.

You need Arch or a derivative with Plasma 6 on Wayland. Log out and back in when it finishes.

## Use

| Shortcut or command | Action |
| --- | --- |
| Super | Open the CyberRice launcher |
| `cyberrice mode light` | Light underwater mode (the default) |
| `cyberrice mode dark` | Dark neon mode |
| `cyberrice mode auto` | Switch at your local sunrise and sunset |
| `cyberrice apply` | Write everything again for the current mode |
| `cyberrice doctor` | Check the session, tools, packages and fonts |
| `cyberrice backup` / `restore` | Take a snapshot / roll back to the latest one |
| `cyberrice uninstall` | Put your original files back |

Every command that writes takes `--dry-run`, and `--verbose` prints full diffs.

## What it does

- **Top bar.** Attached across the top: the glossy launcher orb, system pills for CPU, RAM, temperature and battery that turn amber and red under load, the tray with your background apps, and a round power button.
- **Taskbar.** Attached across the bottom, with Ghostty pinned.
- **Launcher.** A glass menu on Super with search, favorites and every app.
- **Icons.** Windows 7 Aero from AeroThemePlasma, with Breeze filling in any icon it doesn't have.
- **Apps.** One look everywhere. Qt apps use Kvantum and GTK 3 and 4 apps use matching colors. Icons, the dark preference and the cursor follow the mode.
- **Terminal.** Ghostty in the palette's colors, opening fish with fastfetch and the CyberRice logo, plus a pill prompt with the time in Chinese.
- **Cursor.** `CyberRice-Cursor`, a glossy aqua arrow drawn by the Rust tool at 20, 24, 32 and 48 px.
- **Wallpapers.** The aquarium wallpaper from diinki-aero in light mode, set by `[wallpaper] light` in `palette.toml`. Remove that line to get the drawn underwater bubbles back, rotating every 30 minutes. Dark mode rotates 4 neon streak wallpapers.
- **Glass bars.** Both bars use the CyberRice Plasma theme: frosted glass drawn from the palette, with blur behind.
- **Widgets.** Clock, weather porthole, notepad, MP3 player and console widgets. They're installed but not on the desktop; add them from "Add Widgets".
- **Splash and login.** A matching splash screen and SDDM theme.

## Rust

Everything is one Cargo workspace in `crates/`.

| Crate | Does |
| --- | --- |
| `cyberrice-core` | Reads `palette.toml`, colors, templates, backups and the list of changes |
| `cyberrice-theme-gen` | Renders every theme file, the Kvantum SVG, the cursor and the sunrise math |
| `cyberrice-wallpaper` | Draws the wallpapers as SVG and picks the one for the current half hour |
| `cyberrice-cli` | The `cyberrice` command: plans changes, compares them with what Plasma uses, writes them and backs them up |

It reads values the way Plasma does, through `kreadconfig6`, so a second `apply` with nothing new changes nothing. If you change anything under `crates/` or `assets/`, rebuild and apply again:

```bash
cargo build --release
./target/release/cyberrice install
```

## Make it yours

| What | Where |
| --- | --- |
| Every color, both modes | `[light]` and `[dark]` in `palette.toml` |
| Fonts | `[fonts]` in `palette.toml` |
| Sunrise and sunset location | `[location]` in `palette.toml` (otherwise taken from your timezone) |
| Which color goes where in each app | `crates/cyberrice-theme-gen/templates/` |
| Widgets | `assets/plasma/plasmoids/` |
| Panel layout | `assets/plasma/look-and-feel/org.cyberrice.desktop/contents/layouts/` |
| fastfetch logo | `assets/fastfetch/cyberrice-logo.txt` |

Change a color, run `cyberrice apply`, and every app picks it up.

## Uninstall

```bash
cyberrice uninstall
```

This puts back the files that were there before the first install and removes the ones CyberRice created. It doesn't remove packages, the Aero icons or the SDDM theme.

## If something looks off

- **Widgets or the bar didn't change.** Restart Plasma: `systemctl --user restart plasma-plasmashell`.
- **An app still has the old cursor or icons.** Close and reopen it, or log out and back in.
- **The login screen is still Breeze.** Enable it with root:

```bash
sudo cp -r ~/.local/share/cyberrice/sddm/cyberrice /usr/share/sddm/themes/
printf '[Theme]\nCurrent=cyberrice\n' | sudo tee /etc/sddm.conf.d/cyberrice.conf
```

- **Something else.** Run `cyberrice doctor`.

## Credits

Built on [KDE Plasma](https://kde.org/plasma-desktop), [Kvantum](https://github.com/tsujan/Kvantum), [Ghostty](https://ghostty.org), [fastfetch](https://github.com/fastfetch-cli/fastfetch), [fish](https://fishshell.com), [minijinja](https://github.com/mitsuhiko/minijinja), the aquarium wallpaper from [diinki-aero](https://github.com/diinki/diinki-aero) by diinki (MIT), the [Windows 7 Aero icons](https://gitgud.io/aeroshell/atp/aerothemeplasma-icons) from AeroThemePlasma and the [Breeze icons](https://invent.kde.org/frameworks/breeze-icons).
