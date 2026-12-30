// Beer raw reflections: keeps how far every ray went and whose it is, right behind the
// title's program that reads both (src/streamline/hit.rs). The title drops them soon after,
// and the program whose distances rr_hit_keep.hlsl keeps does not run with raw reflections.
// The meaning of the words is that of Tequila v1.0.0's raw_distance.hlsl (GPL-3.0-or-later).
#define RS "RootConstants(num32BitConstants=4, b0), DescriptorTable(SRV(t0)), DescriptorTable(SRV(t1)), UAV(u0)"
cbuffer Ours : register(b0) {
    uint2 picture;
    uint texels; // that the buffer has room for
    uint frame;
};
Texture2D<float2> hit_in : register(t0);
Texture2D<uint> owner_in : register(t1);
// Width, height, 1 (raw), the frame; then a distance per texel, row by row. Width 0: nothing is there.
// What a texel is: > 0 a distance (65504: the ray met nothing), 0: no ray, -1: a ray without a
// distance, -2: left out to save rays, both take a neighbour's; -3: a sample that is no traced ray.
RWByteAddressBuffer kept : register(u0);

bool traced(uint word) {
    return (word & 0x80000000u) != 0u && (word & 0x20000000u) == 0u && word != 0xffffffffu;
}

[RootSignature(RS)]
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    uint2 size, owners;
    hit_in.GetDimensions(size.x, size.y);
    owner_in.GetDimensions(owners.x, owners.y);
    // Only a ray for every pixel is known here: that is what the raw reflections trace.
    bool whole = all(size == owners) && all(size >= picture) && all(size - picture < 64u) && picture.x * picture.y <= texels;
    if (all(id.xy == 0)) {
        kept.Store4(0, uint4(whole ? picture : uint2(0, 0), 1, frame));
    }
    if (!whole || any(id.xy >= picture)) {
        return;
    }
    uint word = owner_in[id.xy];
    float d = hit_in[id.xy].x;
    float out_d = 0.0;
    if (traced(word)) {
        bool number = isfinite(d);
        out_d = number && d < 0.0 ? 65504.0 : (number && d > 0.0 && d < 65504.0 ? d : -1.0);
    } else if (word != 0xffffffffu && (word & 0xa0000000u) == 0xa0000000u) {
        out_d = -2.0;
    } else if (word != 0xffffffffu && (word & 0x20000000u) == 0u) {
        out_d = -3.0;
    }
    kept.Store(16 + 4 * (id.y * picture.x + id.x), asuint(out_d));
}
