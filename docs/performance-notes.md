# Performance notes - 2026-12-12

Nacho Cheese high-tier performance source notes: AMD `release/amd-v1.3.1` line (`87f90178`, 311 commits past the original `v1.3.1-amd-rc.2` base `064df78`), plus the AMD hitch fixes (#3349 + #5242) and selected AMD-safe performance work.
The RX 9060 XT A/B ran on 2026-12-14 (see below); the 6600 and 5600 XT
hardware arms are tracked separately. The base-profile measurements below
are from the stock 1.3.1 + 8 ms build, not this branch.

## Commits

- `163a411` - Fat LTO + `codegen-units = 1` (performance port release profile);
  x86-64-v3 is opt-in via `RUSTFLAGS` for the tested Ryzens.
- `3948b64` - RT VBuffer release counters gated with `LARP_RT_COUNTS`
  (six RaytraceVBuffer shaders; 6d7 included).
- `7e1cb8e` - `RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` on 48 RayQuery shaders,
  253 sites (matches performance port's changelog count exactly).
- fence hook commit - the title fence wait with the 25 ms `WaitOnAddress`
  safety net (`Nacho Cheese #5602`), the `FenceWait` table entry, the
  `wait_on_address`/`wake_address` helper, and the `run.rs` install.
  Opt-in with `LARP_OPT_FENCE_WAIT=1`; default off until the A/B.
- `2f97279e`..`66527988` - AMD hitch fixes: #3349 (on native Windows AMD, do
  not make unasked graphics pipelines only for their blob) and #5242
  (background fill lane after the hold; pipelines created within 36 records
  of a drawn one, at most half the workers). These commits add no shader-cache
  or blob-key change; the branch-wide first run remains Cache: FULL from the
  replacement-shader changes above.

## Inventory findings

- performance port is **NVIDIA-only**; do not run its release on AMD.
- Its device-removed / `0x887A0005`/`0x887A0006` fixes belong to a true
  async-compute queue. Our layer's "compute" queue is a second **DIRECT**
  queue (`queues.rs`, `COMPUTE_TYPE = DIRECT`), so those barrier fixes are
  inert for us. Do not port default-on true compute to AMD.
- The 8 ms `LARP_PIPELINE_WAIT_MS` budget is a frame-wait fix, not the TDR
  fix; our 1.3.1 already has it.
- Do not sync `shaders/replace` wholesale: performance port has 184 names to our 161,
  87 shared names differ, and some differences are our AMD/`precise` fixes.
- Already in 1.3.1: 8 ms budget, warm manifest, alias-pool residency,
  `KEEP_GRAPHICS_PIPELINES`, owned slab, AMD compiler cap (`amdxc64` #208),
  RAY_FLAG in the translator, and the 0.4.7 `amdxc64` descriptor pieces.

## Phase 1 remaining (compile-only)

- `VIEW_SLACK` (typed-buffer view size; #5488/#5522).
- Audio MMCSS `"Pro Audio"` + `THREAD_PRIORITY_TIME_CRITICAL`, MXCSR FTZ/DAZ.

Done in Phase 1: commit-headroom worker throttle (2 GiB / 3 GiB, commit +
physical), `LARP_HITCH_MS` long-frame diagnostics, RT counter gates, RayQuery
flags, Fat LTO, `codegen-units = 1`. `PERFORM_UPDATE` (#5464) is already in
`release/amd-v1.3.1`; do not port it again.

## Phase 2 (needs game A/B, frame-time p99)

Fence-wait on/off; in-world pipeline workers; filled levels; `placeline`,
`cullfirst`, `sweepfree`, `cardwait`; `sendprep` last. RX 9060 (RDNA4) first
for compiler-touching items; RX 6600 (RDNA2) for descriptor/heap/RT items.

## Declined

Default-on true compute; wholesale shader sync; translator rewrites; PGO
binary; NVIDIA-only paths (DLSS/Streamline/MFG/Ray Reconstruction/XeSS/NVAPI).

## Review fixes (2026-12-12)

- The fence hook is opt-in (`LARP_OPT_FENCE_WAIT=1`), default off; the A/B is
  still required. `LARP_OPT_FENCE_WAIT` added to `RUNTIME_ONLY` so the A/B
  does not invalidate the warm manifest.
- Commit-headroom: pure `low_headroom` + a unit test; both readings are
  sampled (commit `SystemCommit`, physical `GlobalMemoryStatusEx`
  `ullAvailPhys`); 2 GiB low / 3 GiB resume. The warning names both.
- RT counters: `-DLARP_RT_COUNTS` is passed to dxc for the diagnostics
  build; the release counters stay off (the replacement README calls them
  diagnostics-only). `target/.shader-replace-rt-counters` stamps the flag
  state beside the folder (never inside it, where the loader would try to
  load it as a shader), and the folder is wiped when it changes, so a
  release/diag switch never reuses DXIL compiled with the other setting.
- **Cache: FULL** - the six RT VBuffer and 48 RayQuery replacement changes
  alter the replacement identity; expect a cold pipeline-blob rebuild on the
  first run after this branch. Upstream `67f33f49` also changes
  `crates/larp-shader/src/emit/rayquery.rs`, which is in
  `larp_shader::sources()` and the shader cache hash, so translated RayQuery
  programs re-translate too.
- Release `codegen-units = 1` (inherited by `diag`/`tracy`, so CI is slower).
  x86-64-v3 is opt-in with
  `RUSTFLAGS="-C target-cpu=x86-64-v3"` for the tested Ryzens; the default
  build is generic x86-64, so a public binary has a fallback. The hitch log
  is rate-limited to one per 2 s.
- Fence test `fence_reached` (equal/ahead/wrap); `wake_address` is gated on
  the hook being installed, so a normal build skips `WakeByAddressAll`. The
  vtable (slot 12) and no-settle assumptions are documented in
  `hooks.rs`; both must be resolved before the A/B enables the hook.
- The 48 RayQuery shaders compile with dxc validation on (dxc's default), and
  the diagnostics and release builds passed, so the DXIL validated; a
  frame-time A/B on hardware is still pending.

## Merge notes (release/amd-v1.3.1)

- The release's `LARP_OPT_FENCE_WAIT` is default-on with a 1 ms timeout; this
  branch keeps the hook opt-in (`1`/`on`/`true`/`yes`) with a 25 ms timeout.
  `docs/environment-variables.md` now matches. The dead default-on
  `perf_flags::opt_fence_wait` helper and its re-exports are removed.
- `LARP_HITCH_MS` (default 65, `0` disables) is documented in
  `docs/environment-variables.md`; the long-frame line is rate-limited to one
  per 2 s.

## 9060 A/B (2026-12-14)

RX 9060 XT, 1080p, FSR, RT on, 16 GB, existing cache folder not reset (larp's
warm manifest was rebuilt for this build and 5,805 pipelines loaded with
blobs; the 6 s fill indicates the AMD driver's shader cache was warm),
`LARP_PIPELINE_WAIT_MS=8`, fence hook off, `stream_budget = 6236`, code
`66527988` (#3349 + #5242):

- 22-minute run, clean exit at 15:54:31, no device removal, 0 dropped draws
  per frame.
- Startup skipped 78,352 unasked graphics pipelines (`amd_skipped_unasked`).
- Background fill: queued 13,158, made 13,154 in 6 s, 4 workers, `after=36`.
- Heavy route (7,006-10,595 draws): 18-23.7 fps, mean 21.7 fps, 85-99% GPU
  busy; peaks 14,725 draws.
- No in-world frame interval over 500 ms. The only >500 ms frames were at
  title/load/menu: 1.05 s (3 draws), 1.43 s (13 draws), 1.94 s (12 draws),
  and 555 ms (0 draws).
- Single run (n=1): the fix run had no >500 ms in-world stalls; this run does
  not by itself isolate #3349 + #5242. 1% / 0.1% lows and max frame were not
  captured (periodic log summaries only); the stock baseline above is from a
  different build and route.

## Base-profile measurements (stock 1.3.1 + 8 ms, not this branch)

RX 9060 XT, 1080p, FSR, RT on, 16 GB, warm cache:

- water scene: 30-37 fps;
- ~4k draws: 33 fps;
- heaviest ~14.8k-draw city: 19-23 fps; 1% lows still short;
- full texture detail is worse than `1 level down` on this system;
- `stream_budget = 6236` for 16 GB, `3977` (Series S) for 8 GB.

## 2026-12-25 shader attack (RX 9060 XT, 2560x1440 FSR 0.75, FG off, default visuals)

Daytime traffic spot (`Behind on Payments` manual save + route `57:1500;44:3000`), GPU-bound. Profiles taken with
`LARP_CARD_TIMES=1` (inflates frame time; compare zones, not raw fps). Baseline GPU work 33.15 ms/frame + 3.02 ms
between-list gaps; the heaviest single pipeline was `PS_OctaVsplit_60c60b2c` + `VS_OctaVsplitWind` at **5.52-5.74
ms/frame** (13 draws/frame). Its translated DXIL was 12,340 instructions from 636 IR instructions (native 681):
`lower.rs`'s bit-exact software f16 narrowing (`f16_bits`, ~50 integer ops per conversion) expanded ~230
conversions (`and` 2,688 / `lshr` 1,737 / `icmp` 1,664 / `select` 1,534 ...).

### FAST_FP (`LARP_SHADER_OPT` bit 512, ported from VODKA v0.8.1 `fast_fp`)

- `f16_bits` emits one hardware `legacyF32ToF16` (DXIL op 130, masked to 16 bits) instead of the software
  sequence for nearest-even callers; round-toward-zero callers (`rtz`, e.g. `v_cvt_pkrtz_f16_f32`) keep the
  exact sequence because the hardware conversion's rounding is implementation-defined (DXIL documents
  toward-zero; native NVIDIA does so, other hosts have been observed to round to nearest-even). `max_min`
  returns native `FMax`/`FMin` directly. Opt-in fast-math, not bit-exact. Tequila/VODKA ship the same pass
  by default on NVIDIA and RX 9000.
- Offline DXIL: `PS_OctaVsplit` 80,198 -> 28,310 B (~12.3k -> 2,722 instructions; 234 hardware conversions,
  the round-toward-zero callers keep the exact sequence); Octa family -60..66%;
  `CS_AlphaTransmissionBlurGaussianX/Y` -53%; other hot compute/draw programs -2..15%.
- Scoped by program hash: per-program membership is a byte in the shader cache key (`shader_cache.rs`,
  `KEYED = 32+1+1+1+32`); the list digest is in the manifest identity (`pipeline/manifest.rs`), so changing the
  list re-translates only listed programs and rebuilds the warm manifest; pipeline blobs recompile only where the
  translated code changed (a 39-hash list warm run took 1m41s after the baseline cache existed).
- Default list: `DEFAULT_FAST_FP_HASHES` (39 hot hashes at the spot) is on when `LARP_FAST_FP_HASHES` is unset;
  `0`/`off`/`false`/`no`/`none` disables; a comma/space list overrides; a value naming no valid hash falls back
  to the default list.
- Measured in-game: Octa pixel zone 5.66 -> **0.80 ms/frame** (card times; graphics queue 34.5-35.1 -> 27.9-30.1
  ms). Spot A/B (30 s dwell, warm): base_a 27.75 fps / 36.0 ms @ 3,738 draws vs combo_a 33.42 fps / 29.8 ms @
  3,708 draws (**+20.4%**); base_c 30.1 fps / 33.9 ms @ 3,495 draws vs combo_c 35.37 fps / 28.0 ms @ 3,573 draws
  (**+17.5%**). `base_b` and `both_c` each crashed with a GPU device removal during world load after a ~0.9 s
  hitch; both were load-phase crashes under repeated launch/exit cycles, not tied to FAST_FP or replacements,
  and remain under watch.

### Tequila v0.6.0 hand-written compute replacements (adapted to our ABI)

Six tuned compute HLSLs from Tequila v0.6.0 (GPL-3.0-or-later, adapted from VODKA v0.8.1) converted to this
layer's replacement ABI via `shaders/replace/promoted_abi.hlsli` (`t252` table lists, `t253` view shifts,
`ResourceDescriptorHeap` views, `b0` user data) and `nacho-tools/convert_tequila_hlds.py`; 8x4 thread group where
the source paired two console groups (`PAIRED` not implemented in this host). Attribution in `CREDITS.md`.
Offline `larp translate --validate --pipelines --list`: replaced + validated + host pipeline created for all six.

- `2dc364df` FinalGather_0: zone 0.631 -> **0.390 ms** (DXIL 24,284 vs 41,652 B)
- `940c2635` FinalGather_1: 0.432 -> **0.255 ms** (25,228 vs 51,620 B)
- `34fb51b8` TemporalResolve: 0.563 -> **0.361 ms** (19,240 vs 33,044 B)
- `fd465200` LuminanceBilateralGrid, `f0c91b4d` GenerateMaterialMasks, `8cb27ccf` RadianceSpatialFilter:
  dropped below the 0.23 ms top-40 cutoff (were 0.329 / 0.271 / 0.240 ms).
- Profile A/B with `LARP_SHADER_REPLACE=<stock 92 + 6>` (card times): graphics queue 32.9-33.5 -> 30.9-31.7 ms;
  fps 27.48 -> 29.26 @ 3,676 -> 3,776 draws; 0 errors; route screenshot visually unchanged (lighting/exposure
  intact). Estimated ~1.1-1.2 ms/frame saved.
- Not converted yet: `bc6ca78d` Gather_Classified (shared `gather_classified.hlsli` with conditional Texture3D/
  Texture2DArray/Texture1D bindings and a different user-data role layout).

### Final default-build verification (2026-12-25)

Final build `bin/larp.exe` 18,251,264 bytes SHA-256 `35625CB4216ADA61DE92C01D554D48AB11A17918020754ADFF7C452EC836E15F`
(39-hash default FAST_FP list + 98 usable replacements: 92 stock + 6 Tequila computes; 0 refused). Warm cache,
2560x1440 output FSR 0.75 (1080p internal), FG off, full textures/default visuals; spot route `57:1500;44:3000`,
30 s dwell, 12 s settle, `n=2` per arm, 0 errors in every clean arm:

| arm | replacements | FAST_FP | fps mean | ms median | draws/frame |
|---|---|---|---|---|---|
| `default_a` | 98 (new) | default 39-hash list | 34.88 | 28.55 | 3,610 |
| `default_b` | 98 (new) | default 39-hash list | 36.57 | 26.85 | 3,577 |
| `fp_off_a` | 98 (new) | `LARP_FAST_FP_HASHES=off` | 31.18 | 32.65 | 3,471 |
| `fp_off_b` | 98 (new) | `LARP_FAST_FP_HASHES=off` | 30.82 | 33.00 | 3,435 |
| `old_exe_a` | 92 (stock) | v1.0.0 engine | 30.12 | 33.90 | 3,480 |
| `old_exe_b` | 92 (stock) | v1.0.0 engine | 30.02 | 33.85 | 3,565 |
| `stock_off_a` | 92 (stock) | `off` | 29.90 | 34.15 | 3,472 |
| `stock_off_b` | 92 (stock) | `off` | 30.02 | 33.85 | 3,479 |

- Default build vs `FAST_FP=off` (same 98 replacements): **+11.9% / +18.7%** fps (28.55/26.85 vs 32.65/33.00 ms).
- Default build vs stock replacements + `off` (same final engine): **+16.7% / +21.8%** fps. New replacements alone
  (`fp_off` vs `stock_off`): ~+3.9% / +2.7% fps (~0.9-1.2 ms).
- Default build vs old v1.0.0 engine + stock: **+15.8% / +21.8%** fps.
- Route screenshots of default/fp_off/old_exe arms visually normal (lighting, exposure, foliage detail intact;
  moving traffic differs with timing).
- Stability: all final-build arms clean. A load-time GPU device-removed failure (0x887A0005, always `5
  submissions sent ahead of 105/106 lists` during the world-load pipeline burst) occurred three times across
  repeated launch/exit cycles, including once on the **old v1.0.0 engine + stock replacements** (`old_exe_b`
  first attempt, kept as `old_exe_b_crash`); it is a pre-existing start-up burst/driver issue, not tied to
  FAST_FP or the adapted replacements, and stays on the watch list.

## 2026-12-25 round 2 shader set and F10 Nacho Lab (RX 9060 XT)

### Round 2 shader set (116 replacements)

- 116 usable replacements ship in the tree (98 before + 18 new HLSLs from the round-2 catalog work;
  see `CREDITS.md`): low-tier TL PBR standard/no-dir/sheen/translucency/NMB, adapted Tequila livery and
  DeferredTexturedStdNC, and compact ABI drop-ins plus three compute shaders. All 18 validated offline
  (`larp translate --validate --pipelines`) and the complete set accepted at launch (`usable=116`,
  `refused=0`).
- The first launch after the rebuild rebuilt the driver/warm manifest (`loaded_with_blob=3830` vs `6051`
  on the next launch) and ran 30-32 fps with 39 `larp_gpu::regions` messages; the next warm launch
  (bisect1/full, 20 s dwell) ran **36.75 fps / 27.3 ms** (window 36.2-38.9 fps, 3,136-3,244 draws), 0 errors.
- Earlier same-session subset A/B (adapt-ab2, 20 s dwell, 12 s settle): `lowtl` +5.7% (37.65 fps @ 3,506),
  `adaptA` +4.4% (37.20 @ 3,445), `adaptB` +3.4% (36.85 @ 3,619) vs base98 35.63 @ 3,677, all 0 errors.
- Final build warm A/B (`2026-12-25-v120-ab`/`ab2`, exe `18FC4F25...`, new exe both arms, 20 s dwell, 12 s
  settle): full 116 `full` **38.70 fps / 25.5 ms** @ 3,612 draws (window 36.4-40.0 fps); `base98` 37.98 / 26.0
  @ 3,439 and `base98b` 37.42 / 26.25 @ 3,517 (mean 37.70 fps / 26.1 ms); 0 errors in clean arms. +2.7% fps
  vs the base mean with ~3% more draws in the full arm. One earlier full-arm attempt (`v120-ab/full`) hit the
  known pre-existing load-time device-removed crash (0x887A0005, "5 submissions sent ahead of 106 lists"),
  then reran clean as `v120-ab2/full`.
- `DEFAULT_FAST_FP_HASHES` is 40 hashes, adding `f8425d3c03df62a0` (CS_MatMulAlignedOperation, +1.6% in
  matmul-fastfp A/B); `f16_bits` now uses the bit-exact `f16_short` sequence for non-FAST_FP programs.

### F10 Nacho Lab (opt-in, off by default)

- Switch: **Display -> Menu -> Nacho Lab (developer options)**, stored as `nacho_lab = 1` in
  `menu_style.ini`; `LARP_MENU_LAB=1` forces it on. Toggling it shows/hides the **Nacho Lab** tab and the
  untested **Advanced** tab live. While off, the untested options and the `sync_interval` row stay hidden
  (new look and classic panel; the classic Untested page is skipped).
- Ten live profiles (Max Low, Ultra Low, Very Low, Low, Medium, Standard, High, Very High, Ultra High,
  Max High): 70 targets each, applied through the menu's own change path (frame-reset fields at the next
  reset, env-fixed settings skipped), with a one-time save of pre-profile values and **Restore my settings**.
  The Lab also holds the 10-second frame-time benchmark (`logs\nacho-benchmark.txt`) and diagnostics report
  (`logs\nacho-diagnostics.txt`).
- UI test `2026-12-25-lab-ui/lab-run2` (exe `A9458CD8...`; final build `18FC4F25...` differs only in the Restore-row help note, staging, 2560x1440 FSR 0.75): reached the world,
  switch on -> Nacho Lab tab + `sync_interval` row appeared live, applied Max Low / Low / Max High (`Active`
  marked), Restore returned `settings.ini` byte-identical to pre-run, switch off -> tabs hidden. Log:
  `nacho_lab -> on`, `max_low applied, 69 settings`, `low applied, 69`, `max_high applied, 69`,
  `restored 69 settings`, `nacho_lab -> off` (69 because `upscaler_mode` was fixed by
  `LARP_UPSCALER_SCALE=0.75`).
- Max High raised VRAM to 15,573 MB against the 14,717 MB layer budget during its frame reset (22
  `larp_gpu::regions` messages at frame 5002 and a 3.0 s reset frame; no crash); after Restore VRAM was
  10,395 MB with no further region messages, and the last one-second line read 28.3 fps at 3,388 draws
  (the pre-F10 line was 37.0 fps at 3,591 draws; the session was not allowed to settle further).
  Max Low and Low logged no region messages. The top profiles are experimental/opt-in.
- Unit tests: `larp-hle` 454 passed (profiles valid/live/monotonic, apply/restore, switch persistence, sync
  interval and classic untested gating, Lab tabs); `larp-core` i18n 13 passed (627 keys in 11 locales).

### RDNA replacements from vodka-rdna 1.5.0-pre.4 and wave-gate trial (2026-12-25)

- Replaced six replacement HLSLs with the improved RDNA-oriented versions from
  `VGLALALA/vodka-rdna` v1.5.0-pre.4 (GPL-3.0-or-later): `2dc364df5d3278b8` (FinalGather_0),
  `34fb51b8a0312e82` (TemporalResolve), `940c2635dc1312f4` (FinalGather_1 SSS), `f0c91b4d2578f5bf`
  (GenerateMaterialMasks), `456f02b52910aabc` (CompositeIndirectDrawBlend) and `e732a8b4bea4c0dd`
  (VS_TileGrid); the four computes compile to 18,240 / 15,260 / 20,700 / 24,324 B DXIL. In-game warm A/B
  (`2026-12-25-rdnaopt1`, new exe both arms, 20 s dwell, 12 s settle): `rdnaopt` 39.12 fps / 25.35 ms
  @ 3,495 draws vs `ref` (previous 116-replacement folder) 39.02 fps / 25.6 ms @ 3,577 draws; 0 errors both
  (final v1.2.1 exe rebuilt from the same tree: 6A51DCA6...).
  +0.26% fps and -0.25 ms with 2.3% fewer draws (≈ +2.7% per draw). Route screenshot rendered normally.
- Trial of vodka-rdna's compute `waveAnyTrue` gating pass (`guarded.rs`, simplified to the per-lane
  wave-fast-skip form, new `LARP_SHADER_OPT` pass bit 128 = 255 mask): 167 larp-shader tests passed after
  declaring `WAVE_OPS` when the pass added a wave op; warm `gates_b` 39.05 fps / 25.5 ms @ 3,497 draws
  (0 errors) vs 39.12 / 25.35 without it - no measurable spot gain, and the changed shader-opt identity
  forced a 12-minute full retranslation/pipeline cold start (`gates_a`). Reverted: default mask stays 127,
  and only the six RDNA replacement HLSLs are kept.
