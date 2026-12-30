// Beer raw reflections, solid things: the samples of this frame's rays in the place of the title's
// filtered picture, weighed as the title's own passes would have on average. A single ray that met a
// lamp is a thousand times brighter than those beside it; as it came it is a spark that jumps from
// pixel to pixel, which Ray Reconstruction shows as boiling.
// From Tequila v1.0.0's raw_energy.hlsl, after Beer 0.15.6 rrraw/energy.rs (GPL-3.0-or-later).
// Pixels the title traced no ray for keep what the title made of them.
Texture2D<float3> samples : register(t0);
Texture2D<float4> material : register(t2);
Texture2D<float> exposure : register(t3);
ByteAddressBuffer scales : register(t4);
cbuffer Title : register(b1) { uint4 title[26]; }
RWTexture2D<uint> lit : register(u0);
RWTexture2D<uint> second_lit : register(u1);
RWByteAddressBuffer gate : register(u2);
// shaders/rr_hit_raw.hlsl: width, height, 1, the frame; then what each pixel's ray was.
RWByteAddressBuffer kept : register(u3);
cbuffer Params : register(b0) {
    uint width;
    uint height;
    uint dual;
    uint phase; // 1, 2: the latch of an indirect dispatch; 3: after one; 0: plain
    uint frame;
    uint flags; // 1: weigh, 2: `kept` is there
    uint2 pad;
}
static const float3 LUMA = float3(0.2125, 0.7154, 0.0721);
static const float MAX_ROUGH_DIFF = 0.1;
static const int NORMAL_DOT_MIN = 235009;

groupshared float2 tile_yr[1024]; // luminance and roughness; roughness < 0: no ray
groupshared uint tile_n[1024];
groupshared float w2_tile[576];
groupshared float w1m_tile[256];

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
void store_sample(uint2 p, float3 rgb) {
    uint word = pack_title_rgb9e5(rgb);
    lit[p] = word;
    if (dual != 0u) second_lit[p] = word;
}
uint hash_u32(uint x) {
    x ^= x >> 16;
    x *= 0x7feb352du;
    x ^= x >> 15;
    x *= 0x846ca68bu;
    x ^= x >> 16;
    return x;
}
float3 decode_normal(uint p) {
    float2 o = float2(p & 0xfffu, (p >> 12) & 0xfffu) * (2.0 / 4095.0) - 1.0;
    float z = 1.0 - abs(o.x) - abs(o.y);
    float t = saturate(-z);
    o.x += (o.x >= 0.0) ? -t : t;
    o.y += (o.y >= 0.0) ? -t : t;
    return normalize(float3(o.x, o.y, z));
}
uint pack_n10(float3 n) {
    int3 q = int3(round(clamp(n, -1.0, 1.0) * 511.0));
    return (uint(q.x) & 1023u) | ((uint(q.y) & 1023u) << 10) | ((uint(q.z) & 1023u) << 20);
}
int3 unpack_n10(uint p) {
    return int3(int(p << 22) >> 22, int(p << 12) >> 22, int(p << 2) >> 22);
}
float3 finite_sample(uint2 p) {
    float3 c = samples[p];
    return select(isfinite(c), max(c, 0.0), 0.0);
}
// Whether the pixel has a sample of its own. Without the words of the rays only light says so.
bool has_ray(uint2 p, bool known, float3 c) {
    if (!known) {
        return any(c > 0.0);
    }
    float ray = asfloat(kept.Load(16u + 4u * (p.y * width + p.x)));
    return ray > 0.0 || ray == -1.0 || ray == -3.0;
}

[numthreads(16, 16, 1)]
void main(uint3 gid : SV_GroupID, uint3 gtid : SV_GroupThreadID, uint3 dtid : SV_DispatchThreadID) {
    if (phase == 1u || phase == 2u) {
        if (!any(dtid)) gate.Store(0, phase - 1u);
        return;
    }
    if (phase == 3u && gate.Load(0) == 0u) return;

    bool inside = dtid.x < width && dtid.y < height;
    bool known = false;
    if ((flags & 2u) != 0u) {
        uint4 head = kept.Load4(0);
        known = head.x == width && head.y == height && head.z == 1u && head.w == frame;
    }
    float in_scale = asfloat(scales.Load(0u));
    float out_scale = asfloat(scales.Load(4u));
    float s1_const = asfloat(title[25].x);
    float s2_const = asfloat(title[9].x);
    float taps = asfloat(title[7].y);
    float light = exposure[uint2(0, 0)];
    uint2 material_size;
    material.GetDimensions(material_size.x, material_size.y);
    bool weigh = (flags & 1u) != 0u && all(material_size >= uint2(width, height))
        && isfinite(light) && light > 0.0
        && isfinite(in_scale) && in_scale > 0.0 && isfinite(out_scale) && out_scale > 0.0
        && isfinite(s1_const) && s1_const >= 0.0 && isfinite(s2_const) && s2_const > 0.0
        && isfinite(in_scale * out_scale)
        && isfinite(s1_const * in_scale * light) && isfinite(s2_const * in_scale * light);
    if (!weigh) {
        if (inside) {
            float3 c = finite_sample(dtid.xy);
            if (has_ray(dtid.xy, known, c)) store_sample(dtid.xy, c);
        }
        return;
    }
    float s1 = s1_const * in_scale * light;
    float s2 = s2_const * in_scale * light;
    uint group_size = isfinite(taps) && taps >= 1.0 ? 1u + min(uint(round(min(taps, 24.0))), 24u) : 3u;

    // The group's pixels and eight around it.
    int2 base = int2(gid.xy) * 16 - 8;
    [unroll] for (uint oy = 0u; oy < 32u; oy += 16u) {
        [unroll] for (uint ox = 0u; ox < 32u; ox += 16u) {
            uint2 l = uint2((gtid.x + 8u + ox) & 31u, (gtid.y + 8u + oy) & 31u);
            int2 at = base + int2(l);
            float2 yr = float2(0.0, -1.0);
            uint n = 0u;
            if (all(at >= 0) && at.x < int(width) && at.y < int(height)) {
                float3 c = finite_sample(uint2(at));
                if (has_ray(uint2(at), known, c)) {
                    float4 mat = material[uint2(at)];
                    if (isfinite(mat.a) && mat.a >= 0.0 && mat.a <= 1.0) {
                        uint3 b = uint3(saturate(mat.rgb) * 255.0 + 0.5);
                        yr = float2(dot(c, LUMA), mat.a);
                        n = pack_n10(decode_normal(b.r | (b.g << 8) | (b.b << 16)));
                    }
                }
            }
            tile_yr[l.y * 32u + l.x] = yr;
            tile_n[l.y * 32u + l.x] = n;
        }
    }
    GroupMemoryBarrierWithGroupSync();

    for (uint idx = gtid.y * 16u + gtid.x; idx < 576u; idx += 256u) {
        uint wy = idx / 24u;
        uint wx = idx - wy * 24u;
        uint lx = wx + 4u;
        uint ly = wy + 4u;
        float2 yr0 = tile_yr[ly * 32u + lx];
        if (yr0.y < 0.0) {
            w2_tile[idx] = -1.0;
            continue;
        }
        int3 n0 = unpack_n10(tile_n[ly * 32u + lx]);
        float w1_0 = 1.0 / (1.0 + s1 * yr0.x);
        float sum_wy = w1_0 * yr0.x;
        float sum_w1 = w1_0;
        uint count = 1u;
        int2 at = base + int2(lx, ly);
        uint h = hash_u32(uint(at.x) * 1973u ^ uint(at.y) * 9277u ^ 17u);
        uint start = h % 81u;
        uint stride = 11u + 3u * ((h >> 8) & 15u);
        for (uint step = 0u; step < 81u && count < group_size; ++step) {
            uint k = (start + step * stride) % 81u;
            if (k == 40u) continue;
            uint nx = uint(int(lx) + int(k % 9u) - 4);
            uint ny = uint(int(ly) + int(k / 9u) - 4);
            float2 yrn = tile_yr[ny * 32u + nx];
            if (yrn.y < 0.0 || abs(yrn.y - yr0.y) > MAX_ROUGH_DIFF) continue;
            if (dot(unpack_n10(tile_n[ny * 32u + nx]), n0) < NORMAL_DOT_MIN) continue;
            float w1n = 1.0 / (1.0 + s1 * yrn.x);
            sum_wy += w1n * yrn.x;
            sum_w1 += w1n;
            count += 1u;
        }
        w2_tile[idx] = 1.0 / (1.0 + s2 * (sum_wy / sum_w1));
        if (wx >= 4u && wx < 20u && wy >= 4u && wy < 20u) {
            w1m_tile[(wy - 4u) * 16u + (wx - 4u)] = sum_w1 / float(count);
        }
    }
    GroupMemoryBarrierWithGroupSync();

    if (!inside) return;
    float3 own = finite_sample(dtid.xy);
    if (!has_ray(dtid.xy, known, own)) return;
    uint lx = gtid.x + 8u;
    uint ly = gtid.y + 8u;
    uint wx = gtid.x + 4u;
    uint wy = gtid.y + 4u;
    float2 yr0 = tile_yr[ly * 32u + lx];
    if (yr0.y < 0.0) {
        store_sample(dtid.xy, own);
        return;
    }
    int3 n0 = unpack_n10(tile_n[ly * 32u + lx]);
    float sum_w2 = 0.0;
    float cnt_w2 = 0.0;
    for (int dy = -4; dy <= 4; ++dy) {
        for (int dx = -4; dx <= 4; ++dx) {
            float w2n = w2_tile[uint(int(wy) + dy) * 24u + uint(int(wx) + dx)];
            if (w2n <= 0.0) continue;
            uint near = uint(int(ly) + dy) * 32u + uint(int(lx) + dx);
            if (abs(tile_yr[near].y - yr0.y) > MAX_ROUGH_DIFF) continue;
            if (dot(unpack_n10(tile_n[near]), n0) < NORMAL_DOT_MIN) continue;
            sum_w2 += w2n;
            cnt_w2 += 1.0;
        }
    }
    float w1_0 = 1.0 / (1.0 + s1 * yr0.x);
    float w1_m = w1m_tile[gtid.y * 16u + gtid.x];
    float w2_0 = w2_tile[wy * 24u + wx];
    float w2_m = cnt_w2 > 0.0 ? sum_w2 / cnt_w2 : w2_0;
    store_sample(dtid.xy, own * ((w1_0 / w1_m) * (w2_0 / w2_m) * in_scale * out_scale));
}
