// Ported from Tequila v0.6.0 shaders/replace/a9a0b814cd938ec0.pixel.hlsl (GPL-3.0-or-later, adapted from
// VODKA v0.8.1); tiled_lighting.hlsli binding helpers adapted to larp-perf-next's replacement ABI.
// a9a0b814cd938ec0, pixel: tiled lighting with the sun, for materials with a layer that lets light through.
#include "promoted_abi.hlsli"
#define SCATTER_LAYER
#include "tiled_lighting.hlsli"
