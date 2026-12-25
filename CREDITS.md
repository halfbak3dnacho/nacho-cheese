# Credits and upstream attribution

Nacho Cheese is a rebranded GPL-3.0-or-later fork of community compatibility-layer work. The
upstream projects, authors and contributors retain their copyrights and attribution; this file
records them for licence compliance and provenance.

## Upstream projects

- **LarpCity / `larp`** and its contributors (GPL-3.0-or-later), including the AMD 1.3.1
  release line and the merged performance test branch. Upstream source:
  https://github.com/larpcity/larp and https://github.com/gamingwithhomie/larp
- **VODKA** performance fork and contributors (GPL-3.0-or-later): AMD-safe performance work
  ported into the base branch (fat LTO/codegen-units, RT VBuffer counter gates, RayQuery flags,
  pipeline fill lane and hitch fixes, fence wait, memory/worker throttles).
- **VIctory** by Marvisak and the original `larp` project by CNF and contributors, and all other
  upstream forks and patch authors whose work is included in the base compatibility layer.
- The game's original creators, publishers and trademark holders are not affiliated with this
  project. No game files or copyrighted game assets are included.

## Specific incorporated changes in this fork

- Native `larp launch` command (this fork, based on the package `bin\launch.ps1` contract).
- Typed buffer view 4 KiB slack (ported from VODKA / upstream larp #5522).
- DirectStorage exact-fill zlib stream fix (from upstream compatibility-layer fix `1d6e6327`).
- VODKA v0.8.1 AMD plain-branch shader rewrite (`emit/bitcode/opt/amd_branches.rs`; from
  iceboerg00/larp-amd, LeagueRaINi #1026, VGLALALA/vodka-rdna, silverspell03 #3969), switch
  `LARP_AMD_PLAIN_BRANCH`.
- Existing base-branch work: AMD pipeline fill lane / unasked blob-only skip (#3349 + #5242),
  RT counter gates, RayQuery flags, fence hook (opt-in), `LARP_HITCH_MS`, commit/physical memory
  throttle, and Fat LTO/codegen-units=1 profile.
- Transition-run barrier joins (Whiskey v0.1.1, adapted via VODKA v0.7.2/0.7.3): merged at
  `9ede21aa` on `perf/next`, reverted at `73f64e9d` after the RX 9060 XT A/B showed no measurable
  gain; kept on branch `perf/transition-runs-main` for reference.
- VODKA v0.8.1 `fast_fp` optimizer pass, adapted as `FAST_FP` (`LARP_SHADER_OPT` bit 512, off by
  default in the mask; scoped per program by the default-on 39-hash `LARP_FAST_FP_HASHES` hot list):
  nearest-even f16 narrowing becomes the hardware `legacyF32ToF16` operation (round-toward-zero
  callers keep the exact sequence) and `v_max_f32`/`v_min_f32` use native `FMax`/`FMin`.
- VODKA v0.8.1 replacement compute shaders `0908c3a85098c08c`, `6f225b641c5b0708` (with
  `water_transmission.hlsli`), `a25ed0e3d4d521ba`, `b1317a69b11072be` and `eae3498e6553afa8`
  (GPL-3.0-or-later; the HLSL files state their upstream lineage).
- VODKA v0.8.1 promoted bindings, constant-buffer stage (`LARP_PROMOTE_CBVS`): translator
  promotion in `emit/lower.rs`, `HostShader::promoted_cbvs`, VSH2 shader cache entries, host root
  CBV binding in `pipeline/host.rs` / `draw.rs`, replacement interface normalization in
  `shader_replace.rs`; the two sun-tile compute programs stay unpromoted (VODKA #2571). The four
  VODKA sidecar replacements that also need promoted SRVs / table SRVs / table UAVs are not
  included.
- Tequila v0.6.0 (recompdev/tequila, GPL-3.0-or-later; adapted from VODKA v0.8.1) hand-written
  replacement compute shaders, converted to this layer's replacement ABI (`promoted_abi.hlsli`:
  `t252` table lists, `t253` view shifts, `ResourceDescriptorHeap` views, `b0` user data):
  `2dc364df5d3278b8` (FinalGather_0), `940c2635dc1312f4` (FinalGather_1),
  `34fb51b8a0312e82` (TemporalResolve), `fd46520032208bed` (LuminanceBilateralGrid),
  `f0c91b4d2578f5bf` (GenerateMaterialMasks), `8cb27ccf2d50c606` (RadianceSpatialFilter). The
  adapted HLSL headers state the source and the changes (binding preamble rewritten; 8x4 thread
  group instead of the paired 8x8 form where the source paired two console groups).

## License notice

All upstream GPL-3.0-or-later work and this fork are distributed under GPL-3.0-or-later. See
[LICENSE](LICENSE) and [SOURCE.md](SOURCE.md). Product names and public documentation use
**Nacho Cheese**; internal executable/configuration identifiers retain their compatibility-layer
names.
