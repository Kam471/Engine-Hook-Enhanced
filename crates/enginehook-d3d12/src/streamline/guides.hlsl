// The opaque pass packs base colour in an sRGB target, a 24-bit octahedral
// normal in GBA with smoothness in R, and encoded reflectance in target 2.
// Read target 0 through an sRGB view. All three outputs are linear RGBA16F.
Texture2D<float4> diffuse : register(t0);
Texture2D<float4> material : register(t1);
Texture2D<float4> specular : register(t2);
Texture2D<float> depth_in : register(t3);
RWTexture2D<float4> diffuseGuide : register(u0);
RWTexture2D<float4> specularGuide : register(u1);
RWTexture2D<float4> surfaceGuide : register(u2);
RWTexture2D<float> distanceGuide : register(u3);
// How far mirrored light went (shaders/rr_hit_keep.hlsl): width, height, 0, 0, then a distance per texel.
RWByteAddressBuffer kept : register(u4);
cbuffer Frame : register(b0) {
    uint2 extent;
    float2 slope;
    float4 cameraRight;
    float4 cameraUp;
    float4 cameraForward;
    float near_plane;
    float far_plane;
    uint flags; // 1: distances are there, 2: depth is, 4: it is inverted
    uint pad;
};

// The distance of the sky and of what the title traces no ray for.
#define SKY_HIT 64.0
#define MIN_HIT 0.12
// Between these roughnesses the title goes from tracing every pixel to none.
#define TRACED_START 0.5
#define TRACED_CUTOFF 0.75

float linear_depth(float d) {
    float rz = (flags & 4u) != 0u ? d : 1.0 - d;
    if (!(rz > 1e-6) || !isfinite(rz)) {
        return 0.0;
    }
    return near_plane * far_plane / (near_plane + rz * (far_plane - near_plane));
}

// The distance at `id` for a surface so rough: the traced texels around it on the same surface, the nearer
// ones counting for more (`larp_hit_distance` of Tequila's guides.hlsl).
float hit_distance(uint2 id, float rough) {
    if ((flags & 1u) == 0u || !(rough < TRACED_CUTOFF)) {
        return SKY_HIT;
    }
    uint2 grid = kept.Load2(0);
    if (any(grid == 0u)) {
        return SKY_HIT;
    }
    uint2 size = extent;
    int2 last = int2(grid) - 1;
    int2 centre = clamp(int2((float2(id) + 0.5) / float2(size) * float2(grid)), int2(0, 0), last);
    bool has_depth = (flags & 2u) != 0u;
    float here = has_depth ? linear_depth(depth_in[id]) : 0.0;
    float edge = here > 0.0 ? max(here * 0.04, 0.08) : 1e9;
    float inverse = 0.0;
    float weights = 0.0;
    [unroll] for (int y = -2; y <= 2; ++y) {
        [unroll] for (int x = -2; x <= 2; ++x) {
            int2 q = clamp(centre + int2(x, y), int2(0, 0), last);
            float d = abs(asfloat(kept.Load(16u + 4u * (uint(q.y) * grid.x + uint(q.x)))));
            if (!isfinite(d) || d <= 0.001) {
                continue;
            }
            float w = x == 0 && y == 0 ? 3.0 : 1.0 / (1.0 + 0.5 * float(x * x + y * y));
            if (here > 0.0 && (x != 0 || y != 0)) {
                uint2 there = min(((2u * uint2(q) + 1u) * size - 1u) / (2u * grid), size - 1u);
                float z = linear_depth(depth_in[there]);
                if (z <= 0.0 || abs(z - here) > edge) {
                    continue;
                }
            }
            inverse += w / clamp(d, MIN_HIT, SKY_HIT);
            weights += w;
        }
    }
    if (!(inverse > 0.0)) {
        return SKY_HIT;
    }
    return lerp(SKY_HIT, clamp(weights / inverse, MIN_HIT, SKY_HIT), saturate((TRACED_CUTOFF - rough) / (TRACED_CUTOFF - TRACED_START)));
}

float3 decodeNormal(float3 bytes) {
    uint3 b = uint3(round(saturate(bytes) * 255.0));
    uint bits = b.r | (b.g << 8u) | (b.b << 16u);
    float2 p = float2(bits & 4095u, bits >> 12u) / 2047.5 - 1;
    float3 n = float3(p, 1 - dot(abs(p), float2(1,1)));
    if (n.z < 0) n.xy = (1 - abs(p.yx)) * float2(p.x < 0 ? -1 : 1, p.y < 0 ? -1 : 1);
    return normalize(n);
}

// Split-sum GGX environment BRDF approximation. Suppress the grazing-angle
// bias for non-specular materials and keep both terms non-negative.
float3 integratedSpecular(float3 f0, float roughness, float nv) {
    float4 k = roughness * float4(-1, -.0275, -.572, .022) + float4(1, .0425, 1.04, -.04);
    float a = min(k.x*k.x, exp2(-9.28 * saturate(abs(nv)))) * k.x + k.y;
    float2 ab = max(0, float2(-1.04, 1.04) * a + k.zw);
    return saturate(f0 * ab.x + ab.y * saturate(f0.g * 50));
}

[numthreads(8,8,1)]
void main(uint3 tid : SV_DispatchThreadID) {
    uint2 p = tid.xy;
    if (any(p >= extent)) return;
    float4 surface = diffuse[p];
    float3 base = surface.rgb;
    float4 packed = material[p];
    float3 enc = specular[p].rgb;
    if (!any(base) && !any(packed) && !any(enc)) {
        diffuseGuide[p] = float4(.5,.5,.5,1);
        specularGuide[p] = float4(0,0,0,1);
        surfaceGuide[p] = 0;
        distanceGuide[p] = SKY_HIT;
        return;
    }
    float3 n = decodeNormal(packed.gba);
    float rough = saturate(1 - packed.r);
    float3 f0 = 1 - (1 - enc*enc) * (1 - enc*enc);
    // The material's kind, the low 5 bits of the base colour's alpha: skin, hair and cloth keep a
    // grey reflectance in red, kind 6 a scaled one (Tequila v1.0.0's guides.hlsl, GPL-3.0-or-later).
    uint kind = (uint)round(saturate(surface.a) * 255.0) & 31u;
    if (kind == 19u || kind == 21u || kind == 22u) f0 = f0.rrr;
    else if (kind == 6u) f0 = (0.0464609563 * max(0.5, saturate(21.5234489 * f0.x))).xxx;
    float2 xy = ((float2(p) + .5) / float2(extent) * 2 - 1) * slope;
    float3 ray = normalize(cameraForward.xyz + xy.x*cameraRight.xyz - xy.y*cameraUp.xyz);
    surfaceGuide[p] = float4(n, rough);
    diffuseGuide[p] = float4(base, 1);
    specularGuide[p] = float4(integratedSpecular(f0, rough, dot(n, -ray)), 1);
    distanceGuide[p] = hit_distance(p, rough);
}
