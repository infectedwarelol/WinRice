# CyberRice install notes

## Commands

- `cargo build --release`, then `./target/release/cyberrice install` (copies itself to `~/.local/bin/cyberrice`).
- `cyberrice mode light|dark|auto`: light is the default; auto switches at local sunrise and sunset.
- Icons: Chicago95 (`yay -S chicago95-theme`, or copy `Icons/Chicago95` from github.com/grassmunk/Chicago95 into `~/.local/share/icons`).
- Every write command accepts `--dry-run`; add `--verbose` for full diffs.
- `cyberrice restore` rolls back the latest backup; `cyberrice uninstall` restores the originals recorded on first install and removes files CyberRice created.

## Location for sunrise and sunset

Taken from `[location] latitude/longitude` in `palette.toml`. When unset, the system timezone is looked up in `/usr/share/zoneinfo/zone1970.tab`. No network calls.

## Weather

The porthole widget reads the Plasma `weather` data engine. Set the source string (`provider|weather|place|id`) in the widget settings. Without one it shows a labeled placeholder.

## SDDM

Install stages the theme at `~/.local/share/cyberrice/sddm/cyberrice`. Enabling it needs root:

    sudo cp -r ~/.local/share/cyberrice/sddm/cyberrice /usr/share/sddm/themes/
    printf '[Theme]\nCurrent=cyberrice\n' | sudo tee /etc/sddm.conf.d/cyberrice.conf

## Gotchas

- `install` resets the Plasma panel and desktop layout; the old `plasma-org.kde.plasma.desktop-appletsrc` is backed up first.
- The tick timer runs every 5 minutes; a light/dark switch creates a new backup snapshot each time.
- The pager switches desktops through `qdbus6 org.kde.KWin /KWin setCurrentDesktop`.
- The lock screen uses the stock Breeze greeter with the CyberRice light wallpaper.
- Assets are read from the repository path compiled into the binary; set `CYBERRICE_ROOT` if the repository moves.
