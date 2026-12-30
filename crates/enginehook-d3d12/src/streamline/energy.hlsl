// Beer 0.15.6 rrraw/energy.rs RGB9E5 packing (GPL-3.0-or-later).
// This preview keeps the original ray budget. The unit-factor variant
// preserves the title resolve at invalid pixels, including empty samples.
Texture2D<float3> samples : register(t0);
RWTexture2D<uint> lit : register(u0);
RWTexture2D<uint> second_lit : register(u1);
RWByteAddressBuffer gate : register(u2);
cbuffer Params : register(b0) { uint width; uint height; uint dual; uint phase; }
uint pack_title_rgb9e5(float3 color) {
    color = float3(color.r > 0.0 ? min(color.r, 65408.0) : 0.0,
                   color.g > 0.0 ? min(color.g, 65408.0) : 0.0,
                   color.b > 0.0 ? min(color.b, 65408.0) : 0.0);
    float peak = max(asfloat(0x37800000u), max(color.r, max(color.g, color.b)));
    uint bias_bits = (asuint(peak) + 0x07804000u) & 0x7f800000u;
    precise float3 mantissa = color + asfloat(bias_bits);
    uint3 m = asuint(mantissa) & 511u;
    uint exponent = (bias_bits << 4u) + 0x10000000u;
    return m.r | (m.g << 9u) | (m.b << 18u) | exponent;
}
[numthreads(8,8,1)]
void main(uint3 tid: SV_DispatchThreadID) {
    if (phase == 1 || phase == 2) {
        if (!any(tid)) gate.Store(0, phase - 1);
        return;
    }
    if (phase == 3 && gate.Load(0) == 0) return;
    uint2 px = tid.xy;
    if (px.x >= width || px.y >= height) return;
    float3 rgb = samples.Load(int3(px,0));
    if (!all(isfinite(rgb)) || !any(rgb > 0)) return;
    uint value = pack_title_rgb9e5(rgb);
    lit[px] = value;
    if (dual != 0) second_lit[px] = value;
}
