// Keeps how far mirrored light went, right behind the title's program that lays its
// reflections over those of the frames before: one of the textures that reads has it in
// red, and the constants of another table begin with how large the reflections are
// (src/streamline/hit.rs). Which part is in use is decided as Tequila v1.0.0's
// `rr_hit.rs` does (GPL-3.0-or-later).
#define RS "RootConstants(num32BitConstants=4, b0), DescriptorTable(SRV(t0)), DescriptorTable(CBV(b1)), UAV(u0)"
cbuffer Ours : register(b0) {
    uint2 picture;
    uint texels; // that the buffer has room for
    uint pad;
};
cbuffer Title : register(b1) { float2 traced; };
Texture2D<float4> hit_in : register(t0);
// Width, height, 0, 0; then a distance per texel, row by row. Width 0: nothing is there.
RWByteAddressBuffer kept : register(u0);

[RootSignature(RS)]
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    uint2 size;
    hit_in.GetDimensions(size.x, size.y);
    uint2 grid = uint2(0, 0);
    if (all(isfinite(traced)) && all(traced >= 1.0) && all(traced <= float2(size) + 0.5)) {
        grid = clamp(uint2(round(traced)), uint2(1, 1), size);
    } else if (all(size <= (picture + 1) / 2)) {
        // Without the title's word only a smaller one is known to be all in use.
        grid = size;
    }
    if (any(grid == 0) || any(grid > picture) || grid.x * grid.y > texels) {
        grid = uint2(0, 0);
    }
    if (all(id.xy == 0)) {
        kept.Store4(0, uint4(grid, 0, 0));
    }
    if (all(id.xy < grid)) {
        float d = hit_in[id.xy].r;
        kept.Store(16 + 4 * (id.y * grid.x + id.x), asuint(isfinite(d) ? d : 0.0));
    }
}
