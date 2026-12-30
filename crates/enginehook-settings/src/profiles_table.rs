//! The title's own values for each console: one row per setting its presets
//! name, by the setting's name; the columns are in
//! [`Profile::ALL`](super::Profile::ALL) order, the first four: Xbox Series S, Xbox Series X,
//! PS5, PS5 Pro. `NONE`: that console's preset does not name the setting.

use crate::knobs::CUSTOM_LEVEL;

/// A setting's key in [`KNOBS`](crate::knobs::KNOBS) and each console's raw
/// value of it.
pub(super) type Row = (&'static str, [Option<u32>; 4]);

const NONE: Option<u32> = None;
const LOW: Option<u32> = Some(0);
const MEDIUM: Option<u32> = Some(1);
const HIGH: Option<u32> = Some(2);
const ULTRA: Option<u32> = Some(3);
const CUSTOM: Option<u32> = Some(CUSTOM_LEVEL);
const OFF: Option<u32> = Some(0);
const ON: Option<u32> = Some(1);

const fn int(value: u32) -> Option<u32> {
    Some(value)
}

const fn real(value: f32) -> Option<u32> {
    Some(value.to_bits())
}

pub(super) const ROWS: &[Row] = &[
    ("ambient_lighting", [MEDIUM, MEDIUM, MEDIUM, MEDIUM]),
    // (The PS5 Pro has the sun's shadows ray traced, `rt_sun` high over cascades at
    // low. The Xbox version's rays do not read the leaves' texture, and trees throw
    // squares; so the map stands here as on the other consoles.)
    ("sun_cascades", [MEDIUM, HIGH, HIGH, HIGH]),
    ("global_illumination", [MEDIUM, MEDIUM, MEDIUM, HIGH]),
    ("hair", [MEDIUM, HIGH, HIGH, HIGH]),
    ("lighting", [MEDIUM, MEDIUM, MEDIUM, MEDIUM]),
    // (The PS5 Pro has the lamps' shadows ray traced too, `rt_local` high over maps
    // at low. A player's picture with these two had grey hair and a milky room; that
    // they are the cause is not proven. The maps stand here as on the other consoles.)
    ("local_light_maps", [LOW, HIGH, HIGH, HIGH]),
    ("planar_reflections", [HIGH, HIGH, HIGH, HIGH]),
    ("particles", [MEDIUM, MEDIUM, MEDIUM, MEDIUM]),
    ("reflections", [LOW, LOW, LOW, LOW]),
    ("taa", [int(2), int(2), int(2), int(2)]),
    ("tessellation", [LOW, HIGH, HIGH, HIGH]),
    ("volumetrics", [CUSTOM, CUSTOM, CUSTOM, CUSTOM]),
    ("water", [CUSTOM, CUSTOM, CUSTOM, CUSTOM]),
    ("particle_lighting", [LOW, HIGH, HIGH, HIGH]),
    ("scattering_volume", [MEDIUM, MEDIUM, MEDIUM, MEDIUM]),
    ("terrain", [LOW, MEDIUM, MEDIUM, MEDIUM]),
    ("terrain_sun_maps", [MEDIUM, MEDIUM, MEDIUM, MEDIUM]),
    ("trees", [LOW, MEDIUM, MEDIUM, MEDIUM]),
    ("imposters", [LOW, MEDIUM, MEDIUM, MEDIUM]),
    ("volumetrics_lighting", [LOW, MEDIUM, MEDIUM, MEDIUM]),
    ("volumetrics_raymarch", [MEDIUM, MEDIUM, MEDIUM, MEDIUM]),
    ("water_lighting", [HIGH, HIGH, HIGH, HIGH]),
    ("water_simulation", [MEDIUM, HIGH, HIGH, HIGH]),
    ("water_tessellation", [LOW, NONE, NONE, NONE]),
    ("rt_structure", [LOW, HIGH, HIGH, ULTRA]),
    ("hair_simulation", [LOW, HIGH, HIGH, HIGH]),
    ("texture_streaming", [LOW, MEDIUM, MEDIUM, MEDIUM]),
    ("grass_sun_occlusion", [LOW, MEDIUM, MEDIUM, MEDIUM]),
    ("draw_distance", [real(1.0), real(1.0), real(1.0), real(1.0)]),
    ("screen_space_sun", [real(0.0), real(0.0), real(0.0), real(0.0)]),
    ("height_map_sun", [real(0.0), real(0.0), real(0.0), real(0.0)]),
    ("tinted_alpha_occlusion", [OFF, ON, ON, ON]),
    ("particle_occlusion", [ON, ON, ON, ON]),
    ("tree_tessellation", [OFF, OFF, OFF, OFF]),
    ("variable_rate_shading", [OFF, OFF, OFF, OFF]),
    ("title_upscaler_level", [int(0), int(2), int(2), int(2)]),
    ("skin_scattering", [MEDIUM, MEDIUM, MEDIUM, MEDIUM]),
    ("textures", [MEDIUM, HIGH, HIGH, HIGH]),
    ("async_compute", [ON, ON, ON, ON]),
    ("decoration_size", [int(1), int(0), int(0), int(0)]),
    ("deep_surface", [HIGH, HIGH, HIGH, HIGH]),
    ("grass_distance", [real(0.8), NONE, NONE, NONE]),
    ("hair_memory", [LOW, HIGH, HIGH, HIGH]),
    ("motion_blur_limit", [real(16.0), real(16.0), real(16.0), real(16.0)]),
    ("motion_blur_strength", [NONE, NONE, NONE, real(1.5)]),
    ("surface_relief", [MEDIUM, MEDIUM, MEDIUM, MEDIUM]),
    ("rt_far_lights", [NONE, NONE, NONE, ON]),
    ("see_through_shadows", [LOW, MEDIUM, MEDIUM, HIGH]),
    ("soft_shadows", [HIGH, HIGH, HIGH, HIGH]),
    ("sharpening", [ON, ON, ON, ON]),
    ("reflection_samples", [int(2), int(2), int(2), int(2)]),
    ("transfer_queues", [ON, ON, ON, ON]),
    ("vehicle_textures", [MEDIUM, ULTRA, ULTRA, ULTRA]),
    ("hd_vehicles", [int(0), int(2), int(2), int(2)]),
    ("fog_full_size", [OFF, OFF, OFF, OFF]),
    ("water_reflection_width", [int(512), int(512), int(512), int(512)]),
    ("water_reflection_height", [int(256), int(256), int(256), int(256)]),
    ("water_screen_reflections", [ON, ON, ON, ON]),
    ("water_waves", [int(1), int(2), int(2), int(2)]),
    ("weapon_textures", [LOW, MEDIUM, MEDIUM, MEDIUM]),
    ("time_cycle", [LOW, MEDIUM, MEDIUM, MEDIUM]),
    ("mip_bias", [real(-1.5), NONE, NONE, NONE]),
    ("triple_buffering", [OFF, OFF, OFF, OFF]),
    ("frame_rate_limit", [int(30), int(30), int(30), int(30)]),
    ("vertical_sync", [int(2), int(2), int(2), int(2)]),
    ("ui_overlay", [ON, NONE, NONE, NONE]),
    ("pause_on_focus_loss", [OFF, OFF, OFF, OFF]),
    ("ai_behaviour", [MEDIUM, HIGH, HIGH, HIGH]),
    ("ai_components", [MEDIUM, HIGH, HIGH, HIGH]),
    ("ai_motion", [MEDIUM, HIGH, HIGH, HIGH]),
    ("ai_time_slices", [MEDIUM, HIGH, HIGH, HIGH]),
    ("audio_voices", [HIGH, HIGH, HIGH, HIGH]),
    ("audio_ambisonics", [HIGH, HIGH, HIGH, HIGH]),
    ("audio_groups", [HIGH, HIGH, HIGH, HIGH]),
    ("audio_metrics", [HIGH, HIGH, HIGH, HIGH]),
    ("audio_slow_updates", [OFF, OFF, OFF, OFF]),
    ("people_density", [MEDIUM, HIGH, HIGH, HIGH]),
    ("traffic_density", [MEDIUM, HIGH, HIGH, HIGH]),
    ("physics", [MEDIUM, HIGH, HIGH, HIGH]),
];

/// The PS5 Pro Preset Loader's picture (Feroz, GPL-3.0-or-later,
/// `data/preset.txt`), as far as this version has the setting: the raw value of
/// each it names. 0 to 3 of a level are low to ultra. Its limit and strength of
/// the motion blur are left out: it turns the blur off.
pub(super) const FEROZ: &[(&str, u32)] = &[
    ("global_illumination", 3),
    ("reflections", 0),
    ("rt_structure", 3),
    ("rt_far_lights", 1),
    ("sun_cascades", 2),
    ("local_light_maps", 2),
    ("soft_shadows", 0),
    ("grass_sun_occlusion", 1),
    ("see_through_shadows", 2),
    ("tinted_alpha_occlusion", 1),
    ("ambient_lighting", 1),
    ("lighting", 1),
    ("particle_lighting", 2),
    ("planar_reflections", 2),
    ("volumetrics_lighting", 1),
    ("water_lighting", 2),
    ("water_simulation", 2),
    ("water_waves", 2),
    ("texture_streaming", 1),
    ("vehicle_textures", 3),
    ("weapon_textures", 1),
    ("decoration_size", 0),
    ("hd_vehicles", 2),
    ("draw_distance", 1.0f32.to_bits()),
    ("trees", 1),
    ("tree_tessellation", 0),
    ("tessellation", 2),
    ("hair_simulation", 2),
    ("hair_memory", 2),
    ("time_cycle", 1),
    ("lens_flare_size", 2),
    ("motion_blur", 0),
];
