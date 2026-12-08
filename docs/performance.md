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
