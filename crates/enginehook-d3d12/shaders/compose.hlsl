// The present's compose (src/present/compose.rs): one full-screen triangle; the pixel
// samples plane 0 (the game plane) and plane 1 (the UI plane) with the bilinear clamp
// sampler at its normalised position, so each plane is scaled to the back buffer (a plane
// of its size lands texel for texel). The root signature is made by the compose.
#include "hdr10.hlsli"
#include "reno4.hlsli"

Texture2D<float4> base_plane : register(t0);
Texture2D<float4> ui_plane : register(t1);
SamplerState linear_clamp : register(s0);
// The HDR10 stage's root constants (present/compose/grade.rs): SDR white in
// nits, whether the RenoDX.4-style DRT grading pass is on, then its controls.
cbuffer Output : register(b0) {
    float white_nits;
    float reno4_active;
    float reno4_game_nits;
    float reno4_peak_nits;
    float reno4_exposure;
    float reno4_contrast;
    float reno4_saturation;
    float reno4_highlights;
    float reno4_shadows;
    float reno4_flare;
    float reno4_blowout;
    float reno4_rolloff;
    float reno4_gamut;
    float reno4_title_peak;
};

struct V { float4 at : SV_Position; float2 uv : TEXCOORD0; };

V vs_main(uint id : SV_VertexID) {
    V v;
    v.uv = float2((id << 1) & 2, id & 2);
    v.at = float4(v.uv * float2(2, -2) + float2(-1, 1), 0, 1);
    return v;
}

// The premultiplied-alpha composite.
float4 ps_main(V v) : SV_Target {
    float3 base = base_plane.SampleLevel(linear_clamp, v.uv, 0).rgb;
    float4 ui = ui_plane.SampleLevel(linear_clamp, v.uv, 0);
    return float4(ui.rgb + base * (1 - ui.a), 1);
}

// Plane 0 alone, scaled.
float4 ps_base(V v) : SV_Target {
    return float4(base_plane.SampleLevel(linear_clamp, v.uv, 0).rgb, 1);
}

// How much of the picture the interface covers, for frame generation: the weight the
// two-plane stages lay plane 1 over plane 0 with.
float4 ps_cover(V v) : SV_Target {
    return saturate(ui_plane.SampleLevel(linear_clamp, v.uv, 0).a).xxxx;
}

// Inverse of the ST 2084 code in `hdr10.hlsli`: PQ-coded BT.2020 RGB to
// linear nits (BT.2020 primaries).
float3 pq_to_nits(float3 pq) {
    float3 p = pow(max(pq, 0.0), 1.0 / 78.84375);
    float3 num = max(p - 0.8359375, 0.0);
    float3 den = max(18.8515625 - 18.6875 * p, 1e-6);
    return pow(num / den, 1.0 / 0.1593017578125) * 10000.0;
}

float3 nits_to_pq(float3 nits) {
    float3 p = pow(max(nits, 0.0) / 10000.0, 0.1593017578125);
    return pow((0.8359375 + 18.8515625 * p) / (1.0 + 18.6875 * p), 78.84375);
}

// The white the title's own picture has at a "Game brightness" of the same number.
static const float TITLE_WHITE = 203.0;

// RenoDX.4's PhotopicDRT over the title's finished picture, adapted from
// `shaders/reno4/control.rs` / `tq_reno4` in Tequila v1.0.0. There it stands in
// place of the title's tone mapping; here the title has done its own already, with
// its own middle grey, contrast and roll-off to the peak it was told. So the
// reference look for untouched light (middle grey at 0.104, contrast 1.56,
// saturation 0.87) is not laid over it a second time: that turned 2 nits into 0.2
// and 1000 into 540. With every control neutral the picture passes as it is, and
// each control works from there. PQ is decoded to linear nits, mapped inside
// BT.2020 and encoded again; the SDR interface is composited afterwards so its
// white stays at `white_nits`.
float3 reno4_grade(float3 pq) {
    float3 nits = pq_to_nits(pq);
    float white = clamp(reno4_game_nits, 48.0, 500.0);
    float peak = max(reno4_peak_nits, white + 1.0);
    photopic_drt::Config cfg = photopic_drt::CreateConfig(peak / white);
    cfg.contrast = max(reno4_contrast, 0.05);
    cfg.exposure = max(reno4_exposure, 0.0);
    cfg.saturation = max(reno4_saturation, 0.0);
    cfg.highlights = max(reno4_highlights, 0.05);
    cfg.shadows = clamp(reno4_shadows, 0.0, 2.0);
    cfg.flare = clamp(reno4_flare, 0.0, 1.5);
    cfg.blowout = saturate(reno4_blowout);
    cfg.highlight_rolloff = clamp(reno4_rolloff, 0.25, 2.5);
    if (reno4_gamut > 0.5) {
        cfg.gamut_to_xyz = photopic_drt::gamut::DCI_P3;
    }
    // The brightest light in the title's picture reaches the peak.
    cfg.white_clip = max(reno4_title_peak / TITLE_WHITE * max(cfg.exposure, 1.0), 0.36);
    float3 inputRGB = clamp(nits, 0.0, 65504.0) / TITLE_WHITE;
    float3 mapped = photopic_drt::ApplyBT2020(inputRGB, cfg);
    return nits_to_pq(clamp(mapped * white, 0.0, peak));
}

// Plane 0 alone of an HDR10 output, graded as `ps_hdr10` grades it: frames without
// an interface, and the picture frame generation is given beside the shown one. A
// picture graded in one and not in the other flickers.
float4 ps_base_hdr10(V v) : SV_Target {
    float3 base = base_plane.SampleLevel(linear_clamp, v.uv, 0).rgb;
    if (reno4_active > 0.5) {
        base = reno4_grade(base);
    }
    return float4(base, 1);
}

// HDR10: plane 0 is the title's picture, already PQ-coded BT.2020. With the
// DRT pass off it passes as it is; with it on it is graded first. Plane 1 is
// the SDR interface, premultiplied sRGB, laid over it on the coded values.
float4 ps_hdr10(V v) : SV_Target {
    float3 base = base_plane.SampleLevel(linear_clamp, v.uv, 0).rgb;
    float4 ui = ui_plane.SampleLevel(linear_clamp, v.uv, 0);
    float a = saturate(ui.a);
    if (reno4_active > 0.5) {
        base = reno4_grade(base);
    }
    return float4(hdr10(ui.rgb / max(a, 1e-4), white_nits) * a + base * (1 - a), 1);
}
