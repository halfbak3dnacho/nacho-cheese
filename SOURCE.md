# Source, provenance and license

Nacho Cheese is a GPL-3.0-or-later fork of the community compatibility layer used for the
high-tier RX 9060 XT build. This file records the required upstream provenance and the local
changes; product documentation uses the Nacho Cheese name.

## Upstream projects and attribution

- Base compatibility layer: LarpCity / `larp` (GPL-3.0-or-later), AMD 1.3.1 line and
  `Larpcity_Vodka-merge` test line at base commit `6a25ea8c` (merge of LarpCity AMD
  `release/amd-v1.3.1` and the VODKA performance port).
  Upstream references:
  - https://github.com/larpcity/larp
  - https://github.com/gamingwithhomie/larp
- VODKA performance fork (GPL-3.0-or-later): performance-port source used by the base branch.
- VIctory by Marvisak and original `larp` by CNF and all contributors; see [CREDITS.md](CREDITS.md)
  and the GPL `LICENSE` for the full upstream notice and contributor history.
- No game files, game code, or copyrighted game assets are included in this repository.

## Changes in this Nacho Cheese source fork

On top of base `6a25ea8c`:

- Integration branch `integration/9060-offline-20261217` (`1e9f93dc`) merges:
  - `perf/native-launcher` (`6a034414`, `e0f63275`): native `larp launch` command, builds
    `apps/larp/src/launch.rs`; keeps the classic PowerShell handoff for `user.ps1`.
  - `fix/view-slack` (`b632e04e`): 4 KiB typed buffer view slack in
    `crates/larp-gpu/src/descriptor/host.rs` (SRV/UAV when window is none; clipped by existing
    copy bounds).
  - `fix/dstorage-zlib-9060` (`cfd9218c`): exact-fill zlib stream handling in
    `crates/larp-hle/src/modules/dstorage.rs` (cherry-picked from `1d6e6327`).
- Public build-banner/docs changes: log/window/overlay/export labels and README/docs now say
  Nacho Cheese; internal compatibility names (`larp.exe`, `LARP_*`, crate identifiers) remain for
  compatibility.
- Public default profile in `apps/larp/src/launch.rs`: `larp launch` defaults to the RX 9060 XT
  profile (Series X unless the in-game settings menu chose Series S, 60 fps, 6236 MB stream
  budget, `LARP_PIPELINE_WAIT_MS=8`, `LARP_HITCH_MS=50`, `LARP_CONTROLS=pad`,
  `LARP_PROMPTS=xbox`, plus existing `LARP_DS_TRIGGERS=1`/`LARP_TRAINER=1`; crash/stall
  diagnostics (`LARP_D3D12_DRED`, `LARP_STALL_S`) remain opt-in; `options.ini` and `user.env`
  override per launch. The explicit 6236 MB budget bypasses the
  layer's automatic one-third cap on cards under 10 GiB; set `stream_budget = default` in
  `options.ini` for those cards so the layer sizes it automatically. The public README omits
  build instructions; build notes remain in `docs/BUILDING.md`.
- Remaining F10/F9 UI strings rebranded (`NACHO CHEESE SETTINGS`, `Default (Nacho Cheese)`) and
  Sol theme applied to the F10 overlay/F9 panel (`overlay.rs`, `overlay/perf.rs`).
- Launcher source added under `launcher/`: `Play Nacho Cheese.exe` (Sol UI, reads/writes
  `game-dir.txt`, starts `bin\larp.exe launch`, options/logs/backup/folder/about actions) and
  `MakeIcon.cs` for the Sol chip icon/banner. Internal `larp.exe`/`LARP_*` names are kept.
- On branch `perf/next` (not in v1.0.0): `perf/transition-runs-main` merged at `9ede21aa`
  (adjacent texture transition runs with explicit mip/slice rectangles; default on, kill switch
  `LARP_TRANSITION_RUNS=0`; still pending its RX 9060 XT ON/OFF A/B and debug-layer validation).

## v1.0.0 release (2026-12-23)

- Tag `nacho-cheese-v1.0.0` (main): release source tree = integration work on
  `integration/9060-ports-20261220` through `dfd8e277` (F10 Sol look with new-look default,
  F9 painted performance card, VODKA AMD plain-branch pass, 5 extra replacement shaders,
  promote-CBV fixes, opt-in async compute `LARP_ASYNC_COMPUTE=1`) plus the auto-profile release
  changes (`aa58016f`): neutral `larp launch` defaults (`frame_rate = auto`,
  `stream_budget = auto`), new `2048x1152` output preset, and launcher auto-detection
  (`987e82f4`). Built binaries: `bin/larp.exe` 18,224,640 bytes SHA-256
  `5F43282CA441417D8CBDC5295704635DBBCC0B0A6D1A602184DD5F92A8CDA822`; `Play Nacho Cheese.exe`
  90,112 bytes SHA-256 `36AD53848342120039AB5381CAF9156E327C48A5C3557D3579C4AE489821571F`.
- Release assets: `nacho-cheese-v1.0.0.zip`, `nacho-cheese-v1.0.0.sha256.txt`,
  `nacho-cheese-v1.0.0-source.zip` (git archive of the tag).

## Source availability

Full corresponding source for this GPL-3.0-or-later build is the tree in this repository
(including `Cargo.toml` / `Cargo.lock`, `apps/`, `crates/`, `shaders/`, `locales/`, `tools/` and
build scripts). The source archive for the low-tier engine (LumeGX-RDNA1) is separate and is not
part of this high-tier build.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE). Copyright and attribution notices of upstream
contributors are retained in the source and in [CREDITS.md](CREDITS.md).
