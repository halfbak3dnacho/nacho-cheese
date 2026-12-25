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
- VIctory by Marvisak (https://github.com/Marvisak/VIctory, GPL-3.0-or-later) and original `larp`
  by CNF and all contributors; see [CREDITS.md](CREDITS.md) and the GPL `LICENSE` for the full
  upstream notice and contributor history.
- LumeGX-RDNA1 / LumeGX 1.0.8 by gabztoo and contributors (GPL-3.0-or-later), including SonicRaT's
  replacement-shader work (PR #45 / commit `4cd580f`): source of the tiled-lighting replacements
  and the `6318f669e4f17d65` composite copy shared with the low-tier build; pulled from the
  low-tier build and modified/adapted for this layer (not an exact merge of upstream).
- Kelvaroq (GPL-3.0-or-later): host-RAM admission floor `LARP_HOST_RAM_FLOOR_MB` (card_budget
  0091/0099), pulled via LarpCity #1162 (`e15cd818`) and adapted to this layer's host structures
  (not an exact merge); see [CREDITS.md](CREDITS.md).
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
- Tried and reverted (not in v1.0.0): `perf/transition-runs-main` merged at `9ede21aa`, reverted at
  `73f64e9d` after the RX 9060 XT daytime-traffic A/B showed no measurable gain (28.81 vs 28.44 fps
  mean, noise); branch `perf/transition-runs-main` kept for reference.

## v1.2.2 release (2026-12-25)

- Tag `nacho-cheese-v1.2.2` (main): provenance/credits update only; no engine, shader, option or
  default change. Engine `bin/larp.exe` (18,350,592 bytes, SHA-256
  `6A51DCA60208CFD47613CA264BB55B8ECA1C9748A5B04F06EBCE82CEE1C64260`) and launcher
  `Play Nacho Cheese.exe` (90,112 bytes, SHA-256
  `36AD53848342120039AB5381CAF9156E327C48A5C3557D3579C4AE489821571F`) are identical to v1.2.1.
  `CREDITS.md` and `SOURCE.md` add Kelvaroq's host-RAM floor (`LARP_HOST_RAM_FLOOR_MB`),
  LumeGX-RDNA1 (gabztoo and contributors) and SonicRaT's replacement-shader work
  (`4cd580f`), with explicit notes that the shaders/code are modified adaptations rather than
  exact merges, and add the VIctory/Marvisak URL and license. Package zip, sidecar and source
  archive were rebuilt with the updated documents.
- Release assets: `nacho-cheese-v1.2.2.zip`, `nacho-cheese-v1.2.2.sha256.txt`,
  `nacho-cheese-v1.2.2-source.zip` (git archive of the tag).

## v1.2.1 release (2026-12-25)

- Tag `nacho-cheese-v1.2.1` (main): upgrades six replacement HLSLs to the RDNA-oriented versions
  from vodka-rdna v1.5.0-pre.4 (`2dc364df`, `34fb51b8`, `940c2635`, `f0c91b4d`, `456f02b5`,
  `e732a8b4`; CREDITS.md). Warm A/B on RX 9060 XT: 39.12 fps / 25.35 ms @ 3,495 draws vs previous
  116 folder 39.02 fps / 25.6 ms @ 3,577 draws (0 errors). No translator, option or default change
  from v1.2.0; `LARP_SHADER_OPT` default mask stays 127. Built binary: `bin/larp.exe` 18,350,592
  bytes SHA-256 `6A51DCA60208CFD47613CA264BB55B8ECA1C9748A5B04F06EBCE82CEE1C64260`;
  `Play Nacho Cheese.exe` 90,112 bytes SHA-256
  `36AD53848342120039AB5381CAF9156E327C48A5C3557D3579C4AE489821571F`.
- Release assets: `nacho-cheese-v1.2.1.zip`, `nacho-cheese-v1.2.1.sha256.txt`,
  `nacho-cheese-v1.2.1-source.zip` (git archive of the tag).

## v1.2.0 release (2026-12-25)

- Tag `nacho-cheese-v1.2.0` (main): adds 18 round-2 replacement HLSLs (116 usable replacements total:
  low-tier TL PBR family, adapted Tequila livery/DeferredTexturedStdNC, compact ABI drop-ins and
  compute shaders; `CREDITS.md`), bit-exact `f16_short` narrowing in `f16_bits` for non-FAST_FP
  programs, default `LARP_FAST_FP_HASHES` hot list grown to 40 (adds CS_MatMulAlignedOperation
  `f8425d3c03df62a0`), and the opt-in F10 **Nacho Lab** (`crates/larp-hle/src/settings/lab.rs`,
  `look.rs`, `menu.rs`, `crates/larp-gpu/src/overlay/perf.rs`): Display -> Menu switch (kept as
  `nacho_lab = 1` in `menu_style.ini`, `LARP_MENU_LAB=1` forces it) showing/hiding the Nacho Lab tab,
  untested Advanced tab and sync-interval row live; ten live performance profiles (Max Low..Max High)
  with pre-profile backup and Restore my settings; 10-second benchmark and diagnostics rows; docs and
  locales updated (627 keys, 11 languages). Defaults keep full textures and no quality-lowering
  profile. Built binaries: `bin/larp.exe` 18,350,592 bytes SHA-256
  `18FC4F2546E25F7440A26A7EA09FA27D20D3D65560E9EB2F24AA0A09C990ED4A`; `Play Nacho Cheese.exe`
  90,112 bytes SHA-256 `36AD53848342120039AB5381CAF9156E327C48A5C3557D3579C4AE489821571F`.
- Release assets: `nacho-cheese-v1.2.0.zip`, `nacho-cheese-v1.2.0.sha256.txt`,
  `nacho-cheese-v1.2.0-source.zip` (git archive of the tag). Package `bin/shader-replace` carries 116
  usable replacements. Spot A/B measurements are in `docs/performance-notes.md` and the release notes.

## v1.1.0 release (2026-12-25)

- Tag `nacho-cheese-v1.1.0` (main): v1.0.0 release plus work through `e160656a` on `perf/next`:
  F10 settings menu fixes (default choices marked in place, Exit tab, frame-reset warnings), scoped
  FAST_FP shader fast path (`LARP_SHADER_OPT` bit 512 / default-on 39-hash `LARP_FAST_FP_HASHES` hot
  list; nearest-even f16 narrowing uses hardware `legacyF32ToF16`, round-toward-zero callers stay
  exact; native `FMax`/`FMin`), per-program FAST_FP shader cache key byte and canonical list digest in
  the warm-manifest identity, `larp translate --save-dxil <DIR>`, and six Tequila v0.6.0 compute
  replacements adapted to this layer's ABI via `shaders/replace/promoted_abi.hlsli` (`2dc364df5d3278b8`,
  `940c2635dc1312f4`, `34fb51b8a0312e82`, `fd46520032208bed`, `f0c91b4d2578f5bf`, `8cb27ccf2d50c606`;
  `apps/larp/build.rs` compiles wide-heap variants for replacements that include `promoted_abi.hlsli`).
  Defaults keep full textures, full detail and no quality-lowering profile. Built binaries: `bin/larp.exe`
  18,251,264 bytes SHA-256 `35625CB4216ADA61DE92C01D554D48AB11A17918020754ADFF7C452EC836E15F`;
  `Play Nacho Cheese.exe` 90,112 bytes SHA-256 `36AD53848342120039AB5381CAF9156E327C48A5C3557D3579C4AE489821571F`.
- Release assets: `nacho-cheese-v1.1.0.zip`, `nacho-cheese-v1.1.0.sha256.txt`,
  `nacho-cheese-v1.1.0-source.zip` (git archive of the tag). Package `bin/shader-replace` carries 98
  usable replacements (92 stock + 6 adapted Tequila computes). Spot A/B measurements are in
  `docs/performance-notes.md` and the release notes.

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
