# Nacho Cheese - high-tier build (RX 9060 XT / RDNA 4)

**Nacho Cheese** is the high-tier public **nacho** build: a community compatibility-layer
source fork for running your own Xbox Series title files on Windows, tuned for an **RX 9060 XT
16 GB (RDNA 4)** with ray tracing kept on. It is the high-tier sibling of the
[`nacho` low-tier build](https://github.com/halfbak3dnacho/nacho) (RDNA 1 / LumeGX 1.0.8).

> **Pre-release / test source.** The latest offline fixes have passed unit/review checks and a
> release build, but the newest integration has not been hardware-tested in-game yet. No
> performance claim is made. Keep the official/previous build as fallback.

This repository contains **no game files, game assets, or ISOs**. You supply your own copy of
the game. Not affiliated with Rockstar Games or Take-Two Interactive.

## What is in this source fork

Base: the compatibility layer's AMD line with selected AMD-safe performance and stability work.
This fork includes:

- Native `larp launch` command - reads `game-dir.txt`, `options.ini` and `user.env` directly in
  Rust instead of launching through the PowerShell wrapper (keeps the same launch contract and
  still hands off to `bin\launch.ps1` when `user.ps1` is present).
- Typed buffer view 4 KiB slack inside host copies (fixes stale fog/cloud tiles in open sky;
  descriptor-host fix, no shader/cache-key change).
- Exact-fill zlib stream handling in DirectStorage decompression (retry for stream end when the
  output buffer fills exactly).
- AMD pipeline background fill lane and unasked blob-only pipeline skip (#3349 + #5242).
- Fat LTO + `codegen-units = 1` release profile; RT VBuffer counters gated; RayQuery
  `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` flags; opt-in title fence wait (`LARP_OPT_FENCE_WAIT=1`);
  `LARP_HITCH_MS` long-frame logging; commit/physical-memory throttle for bulk pipeline workers.
- Nacho Sol theme for the F10 settings menu and F9 performance overlay (charred night, warm
  cream, queso gold, salsa red and jalapeño green), plus the `launcher/` source for the
  Sol-themed `Play Nacho Cheese.exe` launcher and chip icon (`MakeIcon.cs`).
- Launcher graphics tiers: on Play, `Play Nacho Cheese.exe` auto-detects the GPU and applies
  **High** (4K output, FSR Performance 0.5 → 1920×1088 internal; RX 9070/7900 family and
  RTX 4070 Ti/4080/4090, RTX 5070/5080/5090) or **Standard** (1440p output, 1080p source via FSR
  0.75; RX 9060 XT and everything else, including laptop/integrated GPUs). `tier = auto|high|
  standard|custom` in `options.ini` overrides the detection and `custom` leaves your own
  `user.env` resolution/upscaler keys untouched; see `launcher/README.md`.

Not yet included: the adjacent texture transition-runs change is kept on its own branch pending
its 9060 ON/OFF A/B and debug-layer validation.

## Launch

```powershell
bin\larp.exe launch                      # Series X, package folder above bin\
bin\larp.exe launch --console series-s   # Series S
bin\larp.exe launch --intro              # keep the intro video
bin\larp.exe launch --print              # print resolved command/env without starting
```

`larp launch` reads `game-dir.txt`, `options.ini` (`frame_rate`, `stream_budget`,
`fsr_fg_version`) and `user.env`, sets the `run --execute` arguments and `LARP_*` environment,
writes `logs\play.log` (merging `play.log.err` at exit) and returns the title's exit code. If
`user.ps1` exists it hands off to `bin\launch.ps1`.

**Default profile (RX 9060 XT / RDNA 4).** Unless overridden by `options.ini` or `user.env`,
`larp launch` starts with our RX 9060 XT profile:

| Setting | Default |
| --- | --- |
| Console / frame rate | Series X unless the in-game settings menu chose Series S; `LARP_FRAME_RATE=60` |
| Stream budget | `--stream-budget 6236` |
| FSR frame generation | `default` (newest the driver offers) |
| Pipeline first-ask budget | `LARP_PIPELINE_WAIT_MS=8` |
| Long-frame log | `LARP_HITCH_MS=50` |
| Controls / prompts | `LARP_CONTROLS=pad`, `LARP_PROMPTS=xbox` |
| Existing launcher defaults | `LARP_DS_TRIGGERS=1`, `LARP_TRAINER=1` |

Crash/stall diagnostics stay opt-in: the launcher does not set `LARP_D3D12_DRED` (engine default
off) or `LARP_STALL_S` (engine default 20 s); add them to `user.env` when reporting a crash.

`options.ini` and `user.env` in the package folder override these per launch; an empty value in
`user.env` removes a variable. The 6236 MB stream budget is our RX 9060 XT 16 GB setting and is
passed as an explicit `--stream-budget`, which bypasses the layer's automatic one-third cap. On
cards under 10 GiB, set `stream_budget = default` in `options.ini` so the layer sizes the budget
automatically (do not set a manual small-card value; the title's own Series S budget is just under
4000 MB and automatic sizing lowers it for the card). Other useful switches are documented in
[environment-variables.md](docs/environment-variables.md) (for example `LARP_CARD_TIMES=1`,
`LARP_LOG=...`).

The executable and environment/configuration keys keep their internal compatibility-layer names
(`larp.exe`, `LARP_*`, `settings.ini`) so existing game profiles and launchers continue to work;
product branding and public docs use the **Nacho Cheese** name. Source build notes are in
[docs/BUILDING.md](docs/BUILDING.md).

## Notes for RX 9060 XT / RDNA 4

- Ray tracing stays on (VBuffer, RT shadows, water) - this is the high-tier build, not a no-RT
  fallback.
- First run with a new build/cache identity rebuilds affected pipeline blobs once; later runs
  are warm.
- No game files are included or required in this repository. See
  [SOURCE.md](SOURCE.md) and [CREDITS.md](CREDITS.md) for provenance, upstream attribution,
  licence and exact source/commit details.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE), [SOURCE.md](SOURCE.md), and [CREDITS.md](CREDITS.md).
