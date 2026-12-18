# Play Nacho Cheese launcher (Sol theme)

Custom WinForms launcher source for the Nacho Cheese high-tier package.

- `NachoCheeseLauncher.cs` - launcher UI, Options overlay and launch logic (C# 5, .NET Framework
  `csc.exe`). It reads `game-dir.txt` (and writes it when the game folder is chosen), detects the
  active GPU asynchronously for the `GPU / TIER` profile row (prefers a discrete PCI adapter over
  an integrated display adapter on hybrid systems; falls back to `GPU not detected`), then starts `bin\larp.exe launch` in the package
  folder. The Options overlay cycles frame rate
  (`30/40/60`), stream budget (`6236/3977/2500/default`), controls/prompts (`Auto`, `Xbox pad`,
  `PlayStation pad`, `Keyboard + mouse`) and FSR frame generation (`default/3.1`), saving
  `options.ini` or `user.env` immediately. `--self-test` exercises the file helpers.
- `MakeIcon.cs` - generates the Sol-palette chip icon (`assets/nacho-cheese.ico`), icon PNGs
  and the wide banner (`assets/nacho-cheese-banner.png`).
- `build.ps1` - builds `dist\Play Nacho Cheese.exe`, regenerates the icon assets and renders
  headless preview PNGs into `preview\`.
- `app.manifest` - as-invoker x64 DPI-aware manifest.

```powershell
# From the repository root:
powershell -NoProfile -ExecutionPolicy Bypass -File launcher\build.ps1
```

Package layout: place `Play Nacho Cheese.exe` in the package root next to `bin\`, `data\`,
`options.ini`, `game-dir.txt` and (optionally) `user.env`. The launcher writes a
`Play Nacho Cheese.lnk` desktop shortcut on first launch and shows Saves / Open logs / Backup /
Options / Folder / About actions.

The Sol palette is charred night `#1B1512`, warm cream `#FFF3DC`, queso gold `#F6B53C`,
salsa red `#E5483F` and jalapeño green `#7BDA85`. The engine overlay palette in
`crates/larp-gpu/src/overlay.rs` uses the same theme.

Branding changes no shader, renderer, profile or gameplay setting. GPL-3.0-or-later; see
`../LICENSE`, `../SOURCE.md` and `../CREDITS.md`.
