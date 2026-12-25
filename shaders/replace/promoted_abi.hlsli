#ifndef LARP_PROMOTED_ABI_INCLUDED
#define LARP_PROMOTED_ABI_INCLUDED

// Helpers for hand-written replacements ported from Tequila/VODKA's promoted-binding HLSLs to
// this layer's replacement ABI (t252 table lists, t253 view shifts, ResourceDescriptorHeap views,
// b0 user data; see README.md "Bindings"). The conversion replaces the promoted declarations
// (`cbuffer b128+`, `register(t128+/tN/uN, space2)`) with the macros built from these helpers.
#include "view_heap_layout.hlsli"

static const uint PROMOTED_MAX_BYTE = 2147483584u; // (0x1fffffff << 2): byte offsets through raw views
static const uint PROMOTED_MAX_INDEX = 134217727u; // 2^27 - 1 (Buffer<float4> index cap)

ByteAddressBuffer table_lists : register(t252, space1);
ByteAddressBuffer view_shifts : register(t253, space1);

// The table list dword naming the entry (32-byte descriptor) of the root table whose list base dword
// in user data is `table` (the value of the `Table` user-data dword, e.g. ud[1].x or ud[1].y).
uint promoted_tbl_dword(uint table, uint entry)
{
    const uint off = min(((table + entry * 32u) >> 5u) << 2u, PROMOTED_MAX_BYTE);
    return table_lists.Load(off);
}

// A constant-buffer view read as raw bytes (README "Descriptors"): placed constants (top bit of
// the list dword) live in the heap raw view at HEAP_VIEW_SLOT at (e << 4) bytes; otherwise at byte
// 0 of the raw view at heap slot e.
struct PromotedCbv
{
    uint table;
    uint entry;
    uint4 operator[](uint row)
    {
        const uint e = promoted_tbl_dword(table, entry);
        const bool placed = (e >> 31u) != 0u;
        const uint slot = min(placed ? HEAP_VIEW_SLOT : e, NULL_SLOT);
        const uint base = placed ? (e << 4u) : 0u;
        const uint off = min(base + row * 16u, PROMOTED_MAX_BYTE);
        ByteAddressBuffer b = ResourceDescriptorHeap[slot];
        return b.Load4((off >> 2u) << 2u);
    }
};
PromotedCbv promoted_cbv(uint table, uint entry)
{
    PromotedCbv c;
    c.table = table;
    c.entry = entry;
    return c;
}

// The same, typed float4 (cbuffers declared `float4 name[N]` with packed offsets).
struct PromotedCbvF
{
    uint table;
    uint entry;
    float4 operator[](uint row)
    {
        PromotedCbv c;
        c.table = table;
        c.entry = entry;
        return asfloat(c[row]);
    }
};
PromotedCbvF promoted_cbv_f(uint table, uint entry)
{
    PromotedCbvF c;
    c.table = table;
    c.entry = entry;
    return c;
}

// A raw buffer view whose byte shift the HLSL adds itself (the ported code carries the view's
// alignment bias in its offsets, computed by srv_bias/tsrv_bias from view_shifts).
struct PromotedRaw
{
    uint slot;
    uint align4(uint off)
    {
        return (min(off, PROMOTED_MAX_BYTE) >> 2u) << 2u;
    }
    uint Load(uint off)
    {
        ByteAddressBuffer b = ResourceDescriptorHeap[slot];
        return b.Load(align4(off));
    }
    uint2 Load2(uint off)
    {
        ByteAddressBuffer b = ResourceDescriptorHeap[slot];
        return b.Load2(align4(off));
    }
    uint3 Load3(uint off)
    {
        ByteAddressBuffer b = ResourceDescriptorHeap[slot];
        return b.Load3(align4(off));
    }
    uint4 Load4(uint off)
    {
        ByteAddressBuffer b = ResourceDescriptorHeap[slot];
        return b.Load4(align4(off));
    }
    float LoadF(uint off) { return asfloat(Load(off)); }
    float2 LoadF2(uint off) { return asfloat(Load2(off)); }
    float3 LoadF3(uint off) { return asfloat(Load3(off)); }
    float4 LoadF4(uint off) { return asfloat(Load4(off)); }
};
// Heap slot of the raw view at table entry `entry` (an SRV in the title's table).
PromotedRaw promoted_raw_entry(uint table, uint entry)
{
    PromotedRaw r;
    r.slot = min(promoted_tbl_dword(table, entry), NULL_SLOT);
    return r;
}
// Byte alignment shift of the raw view at heap slot `slot` (t253): 0, 4, 8 or 12.
uint promoted_view_shift(uint slot)
{
    const uint at = min(min(slot, 2097151u) << 2u, PROMOTED_MAX_BYTE);
    return view_shifts.Load(at);
}

// A typed Buffer<float4> view in the title's table.
struct PromotedBuf
{
    uint slot;
    float4 operator[](uint i)
    {
        Buffer<float4> b = ResourceDescriptorHeap[slot];
        return b.Load(i);
    }
    float4 Load(uint i)
    {
        Buffer<float4> b = ResourceDescriptorHeap[slot];
        return b.Load(i);
    }
};
PromotedBuf promoted_buf(uint table, uint entry)
{
    PromotedBuf b;
    b.slot = min(promoted_tbl_dword(table, entry), NULL_SLOT);
    return b;
}

// A Texture2D<float4> view in the title's table.
struct PromotedTex
{
    uint slot;
    Texture2D<float4> tex()
    {
        Texture2D<float4> t = ResourceDescriptorHeap[slot];
        return t;
    }
    float4 Load(int3 p) { return tex().Load(p); }
    float4 Load(int3 p, int2 o) { return tex().Load(p, o); }
    float4 GatherRed(SamplerState s, float2 uv) { return tex().GatherRed(s, uv); }
    float4 GatherRed(SamplerState s, float2 uv, int2 o) { return tex().GatherRed(s, uv, o); }
    float4 GatherGreen(SamplerState s, float2 uv) { return tex().GatherGreen(s, uv); }
    float4 GatherGreen(SamplerState s, float2 uv, int2 o) { return tex().GatherGreen(s, uv, o); }
    float4 GatherBlue(SamplerState s, float2 uv) { return tex().GatherBlue(s, uv); }
    float4 GatherBlue(SamplerState s, float2 uv, int2 o) { return tex().GatherBlue(s, uv, o); }
    float4 GatherAlpha(SamplerState s, float2 uv) { return tex().GatherAlpha(s, uv); }
    float4 GatherAlpha(SamplerState s, float2 uv, int2 o) { return tex().GatherAlpha(s, uv, o); }
    float4 Gather(SamplerState s, float2 uv) { return tex().Gather(s, uv); }
    float4 Gather(SamplerState s, float2 uv, int2 o) { return tex().Gather(s, uv, o); }
    float4 Sample(SamplerState s, float2 uv) { return tex().Sample(s, uv); }
    float4 Sample(SamplerState s, float2 uv, int2 o) { return tex().Sample(s, uv, o); }
    float4 SampleGrad(SamplerState s, float2 uv, float2 ddx, float2 ddy) { return tex().SampleGrad(s, uv, ddx, ddy); }
    float4 SampleLevel(SamplerState s, float2 uv, float lod) { return tex().SampleLevel(s, uv, lod); }
    float4 SampleLevel(SamplerState s, float2 uv, float lod, int2 o) { return tex().SampleLevel(s, uv, lod, o); }
};
PromotedTex promoted_tex(uint table, uint entry)
{
    PromotedTex t;
    t.slot = min(promoted_tbl_dword(table, entry), NULL_SLOT);
    return t;
}

// A Texture2D<uint4> view.
struct PromotedTex2DU
{
    uint slot;
    Texture2D<uint4> tex() { Texture2D<uint4> t = ResourceDescriptorHeap[slot]; return t; }
    uint4 Load(int3 p) { return tex().Load(p); }
    uint4 Load(int3 p, int2 o) { return tex().Load(p, o); }
};
PromotedTex2DU promoted_tex2du(uint table, uint entry)
{
    PromotedTex2DU t;
    t.slot = min(promoted_tbl_dword(table, entry), NULL_SLOT);
    return t;
}

// A Texture2DArray<float4> view.
struct PromotedTex2DArray
{
    uint slot;
    Texture2DArray<float4> tex() { Texture2DArray<float4> t = ResourceDescriptorHeap[slot]; return t; }
    float4 Load(int4 p) { return tex().Load(p); }
    float4 Load(int4 p, int2 o) { return tex().Load(p, o); }
    float4 Sample(SamplerState s, float3 uvw) { return tex().Sample(s, uvw); }
    float4 SampleLevel(SamplerState s, float3 uvw, float lod) { return tex().SampleLevel(s, uvw, lod); }
    float4 Gather(SamplerState s, float3 uvw) { return tex().Gather(s, uvw); }
    uint3 GetDimensions() { uint w, h, n; tex().GetDimensions(w, h, n); return uint3(w, h, n); }
};
PromotedTex2DArray promoted_tex2darray(uint table, uint entry)
{
    PromotedTex2DArray t;
    t.slot = min(promoted_tbl_dword(table, entry), NULL_SLOT);
    return t;
}

// A Texture1D<float4> view.
struct PromotedTex1D
{
    uint slot;
    Texture1D<float4> tex() { Texture1D<float4> t = ResourceDescriptorHeap[slot]; return t; }
    float4 Load(int2 p) { return tex().Load(p); }
    float4 Sample(SamplerState s, float loc) { return tex().Sample(s, loc); }
    float4 SampleLevel(SamplerState s, float loc, float lod) { return tex().SampleLevel(s, loc, lod); }
};
PromotedTex1D promoted_tex1d(uint table, uint entry)
{
    PromotedTex1D t;
    t.slot = min(promoted_tbl_dword(table, entry), NULL_SLOT);
    return t;
}

// A Texture3D<float4> view.
struct PromotedTex3D
{
    uint slot;
    Texture3D<float4> tex() { Texture3D<float4> t = ResourceDescriptorHeap[slot]; return t; }
    float4 Load(int4 p) { return tex().Load(p); }
    float4 Load(int4 p, int3 o) { return tex().Load(p, o); }
    float4 Sample(SamplerState s, float3 uvw) { return tex().Sample(s, uvw); }
    float4 SampleLevel(SamplerState s, float3 uvw, float lod) { return tex().SampleLevel(s, uvw, lod); }
};
PromotedTex3D promoted_tex3d(uint table, uint entry)
{
    PromotedTex3D t;
    t.slot = min(promoted_tbl_dword(table, entry), NULL_SLOT);
    return t;
}

// A Texture3D<uint4> view.
struct PromotedTex3DU
{
    uint slot;
    Texture3D<uint4> tex() { Texture3D<uint4> t = ResourceDescriptorHeap[slot]; return t; }
    uint4 Load(int4 p) { return tex().Load(p); }
    uint4 Load(int4 p, int3 o) { return tex().Load(p, o); }
};
PromotedTex3DU promoted_tex3du(uint table, uint entry)
{
    PromotedTex3DU t;
    t.slot = min(promoted_tbl_dword(table, entry), NULL_SLOT);
    return t;
}

// A RWTexture2D<float4> view (descriptor-table UAV in the title's table).
RWTexture2D<float4> promoted_uav(uint table, uint entry)
{
    const uint slot = min(promoted_tbl_dword(table, entry), NULL_SLOT);
    RWTexture2D<float4> t = ResourceDescriptorHeap[slot];
    return t;
}

// A RWTexture2D<uint> view (descriptor-table 32-bit texture UAV in the title's table).
RWTexture2D<uint> promoted_uav_uint(uint table, uint entry)
{
    const uint slot = min(promoted_tbl_dword(table, entry), NULL_SLOT);
    RWTexture2D<uint> t = ResourceDescriptorHeap[slot];
    return t;
}

// A RWTexture3D<float4> view.
RWTexture3D<float4> promoted_uav3d(uint table, uint entry)
{
    const uint slot = min(promoted_tbl_dword(table, entry), NULL_SLOT);
    RWTexture3D<float4> t = ResourceDescriptorHeap[slot];
    return t;
}

// A RWByteAddressBuffer view (descriptor-table raw buffer UAV, shape `raw`).
RWByteAddressBuffer promoted_rwraw(uint table, uint entry)
{
    const uint slot = min(promoted_tbl_dword(table, entry), NULL_SLOT);
    RWByteAddressBuffer b = ResourceDescriptorHeap[slot];
    return b;
}

// A RWBuffer<float4> view (descriptor-table buffer UAV, shape `buf`).
RWBuffer<float4> promoted_rwbuffer(uint table, uint entry)
{
    const uint slot = min(promoted_tbl_dword(table, entry), NULL_SLOT);
    RWBuffer<float4> b = ResourceDescriptorHeap[slot];
    return b;
}

// Byte alignment shift (0, 4, 8 or 12) of the raw view at a table entry.
uint promoted_shift_of(uint table, uint entry)
{
    return promoted_view_shift(promoted_raw_entry(table, entry).slot);
}

#endif
