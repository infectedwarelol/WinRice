# Performance notes

## Changes

- Backups: `winrice apply` and the 5 minute `winrice tick` timer made a new backup on every change and never deleted old ones (51 backups, 182 MB). Now only the 10 newest are kept, plus any backup the ledger needs to restore original files on `winrice uninstall`.
- Baloo: content indexing is off (`baloofilerc` `only basic indexing=true`). The content extractor was using 3.4 GB RAM and steady CPU on a 4 thread CPU. File name search still works.
- KWin: the ShapeCorners effect is off. Windows have square Win7 corners, so it was extra compositor work.
- Stats widget: clicking it no longer opens an empty popup that froze plasmashell.
- Icon theme: `Windows 7 Aero` inherited `oxygen-icons5`, which is not installed, so every icon lookup went through extra fallbacks. It now inherits `breeze-dark,breeze,hicolor` and has an icon cache.

## Measured

- fish command round trip in a pty: 0.18 s before, 0.05 s after.
- RAM used: 8.7 GB before, 7.6 GB after.

## Left as is

These are user apps, not part of the rice: Spotify, Discord, gpu-screen-recorder (replay buffer, about 12% CPU all the time).

## Region screenshot (Super+Shift+S)

- Cause of the slowness: Super+Shift+S launched Spectacle from scratch every time (about 1.2 s of CPU per start).
- `winrice-spectacle.service` keeps one Spectacle running in D-Bus mode. It restarts only on failure: with `Restart=always`, each restarted `spectacle --dbus` handed its arguments to the open Spectacle window and closed it within about 5 s (restart loop until start-limit-hit, 2026-12-09).
- Super+Shift+S is bound to Spectacle's own "Capture Rectangular Region" action. Spectacle's launch shortcut is Print only.
- A KWin script that called Spectacle over D-Bus was faster (median 440 ms vs 1594 ms) but was removed after kwin_wayland crashed (SIGSEGV) on Super+Shift+S on 2026-12-08. No backtrace was saved, so the cause is not confirmed.

## Notifications

- mako from the Hyprland rice is D-Bus activated whenever no notification daemon is running, for example while plasmashell restarts. It then keeps the notification name, so notifications show in mako's style at the top right.
- `mako.service.d/winrice.conf` stops mako from starting in a KDE session.
