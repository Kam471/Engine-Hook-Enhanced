// Beer raw reflections, water and glass: this frame's samples where the title keeps its filtered
// picture of them. From Tequila v1.0.0's raw_layers.hlsl (GPL-3.0-or-later).
Texture2D<float3> samples : register(t0);
Texture2D<uint> owners : register(t1);
RWTexture2D<uint> lit : register(u0);
RWTexture2D<uint> second_lit : register(u1);
RWByteAddressBuffer gate : register(u2);
cbuffer Params : register(b0) {
    uint width;
    uint height;
    uint outputs; // 1: the first is there, 2: the second
    uint phase;   // as in energy.hlsl
}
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
[numthreads(8, 8, 1)]
void main(uint3 id : SV_DispatchThreadID) {
    if (phase == 1u || phase == 2u) {
        if (!any(id)) gate.Store(0, phase - 1u);
        return;
    }
    if (phase == 3u && gate.Load(0) == 0u) return;
    if (id.x >= width || id.y >= height || owners[id.xy] == 0xffffffffu) return;
    float3 color = samples[id.xy];
    if (!(all(color > -65000.0) && all(color <= 65504.0))) color = 0.0;
    uint word = pack_title_rgb9e5(color);
    if ((outputs & 1u) != 0u) lit[id.xy] = word;
    if ((outputs & 2u) != 0u) second_lit[id.xy] = word;
}
