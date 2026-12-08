# WinRice install notes

## Commands

- `cargo build --release`, then `./target/release/winrice install` (copies itself to `~/.local/bin/winrice`).
- `winrice mode light|dark|auto`: light is the default; auto switches at local sunrise and sunset.
- Icons: Windows 7 Aero (`yay -S aerothemeplasma-icons-git`, or copy `Windows 7 Aero` from gitgud.io/aeroshell/atp/aerothemeplasma-icons into `~/.local/share/icons`).
- Every write command accepts `--dry-run`; add `--verbose` for full diffs.
- `winrice restore` rolls back the latest backup; `winrice uninstall` restores the originals recorded on first install and removes files WinRice created.

## Location for sunrise and sunset

Taken from `[location] latitude/longitude` in `palette.toml`. When unset, the system timezone is looked up in `/usr/share/zoneinfo/zone1970.tab`. No network calls.

## Weather

The porthole widget reads the Plasma `weather` data engine. Set the source string (`provider|weather|place|id`) in the widget settings. Without one it shows a labeled placeholder.

## SDDM

Install stages the theme at `~/.local/share/winrice/sddm/winrice`. Enabling it needs root:

    sudo cp -r ~/.local/share/winrice/sddm/winrice /usr/share/sddm/themes/
    printf '[Theme]\nCurrent=winrice\n' | sudo tee /etc/sddm.conf.d/winrice.conf

## Gotchas

- `install` resets the Plasma panel and desktop layout; the old `plasma-org.kde.plasma.desktop-appletsrc` is backed up first.
- The tick timer runs every 5 minutes; a light/dark switch creates a new backup snapshot each time.
- The lock screen uses the stock Breeze greeter with the WinRice light wallpaper.
- Assets are read from the repository path compiled into the binary; set `WINRICE_ROOT` if the repository moves.
