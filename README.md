# WinRice

Created by [@infectedwarelol](https://github.com/infectedwarelol).

![The WinRice desktop with the glass taskbar and the Windows 7 wallpaper](screenshots/desktop.png)

WinRice is a Windows 7 Aero rice for KDE Plasma 6 on Arch Linux. It has a glass taskbar with the real Start orb, a two-column Start menu, the Windows 7 Aero icons, see-through glass everywhere and the Windows 7 flag in fastfetch. Everything is colored from one file, `palette.toml`. A small Rust tool turns it into themes for Plasma, Kvantum, GTK, Konsole, Ghostty, fastfetch, fish, Firefox, the cursor and the login screen. It has a light mode and a dark mode, and it can switch between them at sunrise and sunset.

| Windows | Start menu | Terminal |
| --- | --- | --- |
| ![Dolphin and Ghostty in Aero glass frames](screenshots/windows.png) | ![The two-column Start menu](screenshots/start-menu.png) | ![Ghostty with fastfetch and the Windows 7 flag](screenshots/terminal.png) |

| Light mode | Dark mode |
| --- | --- |
| ![Dolphin in light mode](screenshots/light-mode.png) | ![Dolphin in dark mode](screenshots/dark-mode.png) |

## Install

Clone the repo, build it, then run the installer as your normal user. It asks for sudo when it needs packages.

```bash
git clone https://github.com/infectedwarelol/WinRice.git ~/WinRice
cd ~/WinRice
cargo build --release
./target/release/winrice install
```

The installer:

- installs Plasma's companions (Kvantum, Konsole, Ghostty, fastfetch, qt6-svg) and the Inter, Noto Sans CJK and JetBrains Mono fonts
- backs up every file it is about to touch to `~/.local/share/winrice/backup`
- writes the color schemes, Kvantum themes, GTK colors, terminal themes, fastfetch, fish prompt, Firefox styles and cursor
- installs the WinRice Plasma theme, the `org.winrice.desktop` Look-and-Feel, its splash screen, taskbar and widgets
- copies itself to `~/.local/bin/winrice` and starts a systemd timer that keeps the mode and wallpaper up to date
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
| Super | Open the Start menu |
| `winrice mode light` | Light mode (the default) |
| `winrice mode dark` | Dark mode |
| `winrice mode auto` | Switch at your local sunrise and sunset |
| `winrice apply` | Write everything again for the current mode |
| `winrice doctor` | Check the session, tools, packages and fonts |
| `winrice backup` / `restore` | Take a snapshot / roll back to the latest one |
| `winrice uninstall` | Put your original files back |

Every command that writes takes `--dry-run`, and `--verbose` prints full diffs.

## What it does

- **Taskbar.** One see-through glass bar across the bottom, like Windows 7. It has the Start orb, pinned and open apps, pills for CPU, RAM, temperature and battery that turn amber and red under load, the tray, a clock with the date under it, and a show desktop button.
- **Start menu.** Two columns like Windows 7. On the left are your programs, All Programs and "Search programs and files". On the right are your user tile, Documents, Pictures, Music, Downloads, Computer, Control Panel and Terminal, with Shut down at the bottom.
- **Icons.** Windows 7 Aero from AeroThemePlasma, with Breeze filling in any icon it doesn't have.
- **Apps.** One look everywhere. Qt apps use Kvantum and GTK 3 and 4 apps use matching colors. The icons, the dark preference and the cursor follow the mode.
- **Terminal.** Ghostty, see-through like the taskbar, in the palette's colors. It opens fish with fastfetch and the Windows 7 flag, and a pill prompt.
- **Cursor.** `WinRice-Cursor`, a glossy arrow drawn by the Rust tool at 20, 24, 32 and 48 px.
- **Wallpapers.** Set your own with `[wallpaper] light` and `dark` in `palette.toml`. Without them, WinRice draws its own and rotates them every 30 minutes.
- **Widgets.** Clock, weather, notepad, MP3 player and console widgets. They're installed but not on the desktop; add them from "Add Widgets".
- **Splash and login.** A matching splash screen and SDDM theme.

## Rust

Everything is one Cargo workspace in `crates/`.

| Crate | Does |
| --- | --- |
| `winrice-core` | Reads `palette.toml` and handles colors, templates, backups and the list of changes |
| `winrice-theme-gen` | Renders every theme file, the Plasma glass, the Kvantum SVG, the cursor and the sunrise math |
| `winrice-wallpaper` | Draws the built-in wallpapers and picks the one for the current half hour |
| `winrice-cli` | The `winrice` command: plans changes, compares them with what Plasma uses, writes them and backs them up |

It reads values the way Plasma does, through `kreadconfig6`, so a second `apply` with nothing new changes nothing. If you change anything under `crates/` or `assets/`, rebuild and install again:

```bash
cargo build --release
./target/release/winrice install
```

## Make it yours

| What | Where |
| --- | --- |
| Every color, both modes | `[light]` and `[dark]` in `palette.toml` |
| Fonts | `[fonts]` in `palette.toml` |
| Wallpaper | `[wallpaper] light` and `dark` in `palette.toml`, a file name in `assets/wallpapers` or a full path |
| Sunrise and sunset location | `[location]` in `palette.toml` (otherwise taken from your timezone) |
| Which color goes where in each app | `crates/winrice-theme-gen/templates/` |
| Taskbar glass | `crates/winrice-theme-gen/templates/panel-background.svg.j2` |
| How see-through the terminal is | `background-opacity` in `crates/winrice-theme-gen/templates/ghostty.config.j2` |
| Widgets and the Start menu | `assets/plasma/plasmoids/` |
| Taskbar layout | `assets/plasma/look-and-feel/org.winrice.desktop/contents/layouts/` |

Change a color, run `winrice apply`, and every app picks it up.

## Uninstall

```bash
winrice uninstall
```

This puts back the files that were there before the first install and removes the ones WinRice created. It doesn't remove packages, the Aero icons or the SDDM theme.

## If something looks off

- **The taskbar or Start menu didn't change.** Restart Plasma: `systemctl --user restart plasma-plasmashell`.
- **An app still has the old cursor or icons.** Close and reopen it, or log out and back in.
- **The login screen is still Breeze.** Enable it with root:

```bash
sudo cp -r ~/.local/share/winrice/sddm/winrice /usr/share/sddm/themes/
printf '[Theme]\nCurrent=winrice\n' | sudo tee /etc/sddm.conf.d/winrice.conf
```

- **Something else.** Run `winrice doctor`.

## Credits

Built on [KDE Plasma](https://kde.org/plasma-desktop), [Kvantum](https://github.com/tsujan/Kvantum), [Ghostty](https://ghostty.org), [fastfetch](https://github.com/fastfetch-cli/fastfetch), [fish](https://fishshell.com), [minijinja](https://github.com/mitsuhiko/minijinja), the aquarium wallpaper from [diinki-aero](https://github.com/diinki/diinki-aero) by diinki (MIT), the [Windows 7 Aero icons](https://gitgud.io/aeroshell/atp/aerothemeplasma-icons) from AeroThemePlasma and the [Breeze icons](https://invent.kde.org/frameworks/breeze-icons).
