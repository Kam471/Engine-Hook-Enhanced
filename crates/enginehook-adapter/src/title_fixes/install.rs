//! Site rows and installation of the title fixes. Only the rows a switched-on
//! fix names are used: all of them are decoded and compared with the image,
//! and every address resolved from them, before the first write.

use enginehook_contract::refusal::Refusal;
use enginehook_seam::install::{self, Names};
use enginehook_seam::sitetable::{ImageIdentity, SiteEntry, SiteTable};
use enginehook_seam::{call_site, call_stub, detour, jump_stub, patch};
use enginehook_settings::fixes::{Fix, Fixes};

use crate::cpu_heaps::far_jump;

use super::buffers::{self, TitleLock};
use super::{
    SEAM, WEATHER_UPDATE, broken_halves, detail, draw_search, drop_fade, empty_request, exposure, file_type, first_move, fog, frame_pool,
    full_reflections, half_placed, lamp_maps, light_cache, missing_part, model_key, node_lock, photo_flash, rain, record_sets, reflections, reset_pass, rope_step, save_wait, script_end, unsubscribe, view_edges,
    water_step, weather,
};

const ROWS: &str = include_str!("../../sites/title-fixes.toml");

const BAD_TABLE: Refusal = Refusal::new("title-fixes-site-table");
const BAD_IMAGE: Refusal = Refusal::new("title-fixes-image-mismatch");
const BAD_ROW: Refusal = Refusal::new("title-fixes-site-row");
const BAD_BYTES: Refusal = Refusal::new("title-fixes-site-bytes");
const PATCH_FAILED: Refusal = Refusal::new("title-fixes-patch-failed");
const REFUSALS: Names = Names { image: BAD_IMAGE, row: BAD_ROW, bytes: BAD_BYTES };

/// What a row is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Form {
    /// `to` is written over the bytes.
    Patch { to: Vec<u8> },
    /// A function whose entry goes to our hook.
    Detour,
    /// A direct call to `target` that goes to our hook.
    Call { target: usize },
    /// Instructions replaced by a jump to a stub of ours that does their work.
    Stub,
    /// Compared only: an instruction whose operand is `target`.
    Reaches { target: usize },
    /// Compared only: the first bytes of a function we call.
    Entry,
}

impl Form {
    pub fn writes(&self) -> bool {
        matches!(self, Form::Patch { .. } | Form::Detour | Form::Call { .. } | Form::Stub)
    }
}

#[derive(Debug)]
pub struct Row<'a> {
    pub name: &'a str,
    pub fixes: Vec<Fix>,
    pub rva: usize,
    pub bytes: &'a [u8],
    pub form: Form,
}

/// The address the 32-bit operand at `operand` of the instruction names,
/// `tail` bytes of it following the operand.
fn reached(rva: usize, bytes: &[u8], operand: usize, tail: usize) -> Option<usize> {
    let end = operand.checked_add(4)?;
    let displacement = i32::from_le_bytes(bytes.get(operand..end)?.try_into().ok()?);
    let next = rva.checked_add(bytes.len())?;
    (end.checked_add(tail)? == bytes.len()).then(|| next.checked_add_signed(displacement as isize))?
}

pub fn decode(entry: &SiteEntry) -> Result<Row<'_>, Refusal> {
    entry.verify().map_err(|_| BAD_ROW)?;
    let rva = entry.rva.and_then(|rva| usize::try_from(rva).ok()).ok_or(BAD_ROW)?;
    let text = |key: &str| entry.fields.get(key).and_then(|f| f.as_str()).ok_or(BAD_ROW);
    let number = |key: &str| {
        entry.fields.get(key).and_then(|f| f.as_int()).and_then(|v| usize::try_from(v).ok()).ok_or(BAD_ROW)
    };
    let target = || {
        let target = number("target_rva")?;
        let named = reached(rva, &entry.bytes, number("operand")?, number("tail")?);
        if named == Some(target) { Ok(target) } else { Err(BAD_ROW) }
    };
    let form = match text("form")? {
        "patch" => {
            let to = install::hex_pairs(text("to")?).filter(|to| to.len() == entry.bytes.len() && *to != entry.bytes).ok_or(BAD_ROW)?;
            Form::Patch { to }
        }
        "detour" => Form::Detour,
        "call" if entry.bytes.len() == 5 && entry.bytes[0] == 0xE8 => Form::Call { target: target()? },
        "reaches" => Form::Reaches { target: target()? },
        "stub" => Form::Stub,
        "entry" => Form::Entry,
        _ => return Err(BAD_ROW),
    };
    let fixes = text("fix")?
        .split(',')
        .map(|key| Fix::ALL.into_iter().find(|fix| fix.key() == key).ok_or(BAD_ROW))
        .collect::<Result<_, _>>()?;
    Ok(Row { name: &entry.name, fixes, rva, bytes: &entry.bytes, form })
}

/// The rows by name, with the image they are resolved in.
struct Sites<'r, 'a> {
    rows: &'r [Row<'a>],
    base: usize,
}

impl Sites<'_, '_> {
    fn row(&self, name: &str) -> Result<&Row<'_>, Refusal> {
        self.rows.iter().find(|row| row.name == name).ok_or(BAD_ROW)
    }

    /// The draw search's stub, with the two places it goes on to.
    fn draw_search(&self) -> Result<Vec<u8>, Refusal> {
        Ok(draw_search::stub(self.at("draw_search_round")?, self.at("draw_search_leave")?))
    }

    /// The address a row stands for: its target, or itself for a function.
    fn at(&self, name: &str) -> Result<usize, Refusal> {
        let row = self.row(name)?;
        match row.form {
            Form::Call { target } | Form::Reaches { target } => Ok(self.base + target),
            Form::Entry => Ok(self.base + row.rva),
            Form::Patch { .. } | Form::Detour | Form::Stub => Err(BAD_ROW),
        }
    }

    fn vehicle_lock(&self) -> Result<TitleLock, Refusal> {
        Ok(TitleLock { object: self.at("range_lock")?, take: self.at("range_lock_take")?, give: self.at("unlock")? })
    }

    fn weather(&self) -> Result<weather::At, Refusal> {
        Ok(weather::At {
            on_mission: self.at("on_mission")?,
            preset_manager: self.at("preset_manager")?,
            override_type: self.at("override_type")?,
            forced_type: self.at("forced_type")?,
            frozen: self.at("frozen")?,
            transition_from: self.at("transition_from")?,
            over_type: self.at("over_type")?,
            release_pending: self.at("release_pending")?,
            hold_until: self.at("hold_until")?,
            active_set: self.at("active_set")?,
            active_cycle: self.at("active_cycle")?,
            sets: self.at("sets")?,
            set_count: self.at("set_count")?,
            day_patterns: self.at("day_patterns")?,
            day_pattern_count: self.at("day_pattern_count")?,
            clock: self.at("clock")?,
            hold_expired: self.at("hold_expired")?,
            release_weather: self.at("release_weather")?,
            set_season: self.at("set_season")?,
            flag_set: self.at("flag_set")?,
            lock: TitleLock {
                object: self.at("weather_lock")?,
                take: self.at("weather_lock_take")?,
                give: self.at("unlock")?,
            },
        })
    }

    fn reflections(&self) -> Result<reflections::At, Refusal> {
        Ok(reflections::At {
            buffers: [self.at("reflections_first_buffers")?, self.at("reflections_second_buffers")?],
            views: [self.at("reflections_first_views")?, self.at("reflections_second_views")?],
        })
    }

    fn full_reflections(&self) -> Result<full_reflections::At, Refusal> {
        let groups = self.at("reflection_filter_groups")?;
        if self.at("reflection_water_groups")? != groups {
            return Err(BAD_ROW);
        }
        Ok(full_reflections::At {
            halved: self.at("reflections_halved")?,
            half: [self.at("reflection_half_first")?, self.at("reflection_half_second")?],
            full: [self.at("reflection_full_first")?, self.at("reflection_full_second")?],
            groups,
        })
    }

    fn lamp_maps(&self) -> Result<lamp_maps::At, Refusal> {
        let count = self.at("lamp_map_count")?;
        if self.at("lamp_map_extra_count")? != count {
            return Err(BAD_ROW);
        }
        Ok(lamp_maps::At { count, maps: self.at("lamp_map_tiers")? })
    }

    /// The last step of the maker the call goes to is the one compared as an entry.
    fn half_placed(&self) -> Result<half_placed::At, Refusal> {
        let store = self.at("half_placed_ready")?;
        if self.at("half_placed_store")? != store {
            return Err(BAD_ROW);
        }
        Ok(half_placed::At { pool: self.at("half_placed_pool")?, store })
    }

    fn light_cache(&self) -> Result<light_cache::At, Refusal> {
        // The request goes one byte behind where the title put it.
        self.patch_names("light_cache_asked", 7, 2, 1, "light_cache_loading")?;
        Ok(light_cache::At {
            make: self.at("light_cache_make")?,
            row: self.at("light_cache_row")?,
            counts: [self.at("light_cache_first")?, self.at("light_cache_second")?],
        })
    }

    fn exposure(&self) -> Result<exposure::At, Refusal> {
        let dispatch = self.at("histogram_count")?;
        if self.at("histogram_average")? != dispatch {
            return Err(BAD_ROW);
        }
        Ok(exposure::At {
            dispatch,
            request: self.at("state_request")?,
            views: [self.at("histogram_view")?, self.at("histogram_depth_view")?],
            followed: self.at("followed_resources")?,
        })
    }

    fn record_sets(&self) -> Result<record_sets::At, Refusal> {
        Ok(record_sets::At {
            add: self.at("record_set_add")?,
            drop: self.at("record_drop")?,
            close: self.at("record_set_close")?,
        })
    }

    fn missing_part(&self) -> Result<missing_part::At, Refusal> {
        Ok(missing_part::At {
            part: self.at("part_lookup")?,
            request: self.at("part_request")?,
            maker: self.at("part_maker")?,
        })
    }

    fn reset_pass(&self) -> Result<[usize; 2], Refusal> {
        Ok([self.at("reset_pass_target")?, self.at("reset_pass_effect")?])
    }

    /// The stub of one of the two unsubscribes: it goes on behind the bytes
    /// it replaces, or to the function's end.
    fn unsubscribe(&self, name: &str) -> Result<Vec<u8>, Refusal> {
        let row = self.row(name)?;
        let count = *row.bytes.get(3).ok_or(BAD_ROW)?;
        let walk = self.base + row.rva + row.bytes.len();
        Ok(unsubscribe::stub(count, walk, self.at(&format!("{name}_end"))?))
    }

    /// The copy of a photo and what it goes on to. The pass reads the white it
    /// lays over the picture where our hook does.
    fn photo_flash(&self) -> Result<[usize; 2], Refusal> {
        self.at("photo_white")?;
        let read_at = self.row("photo_white")?.bytes.get(4..);
        if read_at != Some(&photo_flash::ALPHA.to_le_bytes()) {
            return Err(BAD_ROW);
        }
        Ok([self.at("photo_copy")?, self.at("photo_step")?])
    }

    /// The frame counter both reads of the save wait name.
    fn save_wait(&self) -> Result<usize, Refusal> {
        let counter = |name: &str| {
            let row = self.row(name)?;
            reached(row.rva, row.bytes, 2, 0).ok_or(BAD_ROW)
        };
        let named = counter("save_wait_begin")?;
        if counter("save_wait_over")? == named { Ok(self.base + named) } else { Err(BAD_ROW) }
    }

    /// The stub of the empty request: it goes on behind the bytes it replaces,
    /// or to the loop's look at the request.
    fn empty_request(&self) -> Result<Vec<u8>, Refusal> {
        let row = self.row("empty_request")?;
        Ok(empty_request::stub(self.base + row.rva + row.bytes.len(), self.at("empty_request_again")?))
    }

    /// The question the driver of a node's step asks; the two halves' calls,
    /// which ours takes out, name the same one.
    fn node_question(&self) -> Result<usize, Refusal> {
        let question = self.at("node_step_question")?;
        for half in ["node_step_timed", "node_step_untimed"] {
            let row = self.row(half)?;
            if row.bytes[0] != 0xE8 || reached(row.rva, row.bytes, 1, 0).map(|named| self.base + named) != Some(question) {
                return Err(BAD_ROW);
            }
        }
        Ok(question)
    }

    /// The 32-bit operand of our own first instruction of `patch`, `len` bytes
    /// long with `tail` behind the operand, names what the row `named` does.
    fn patch_names(&self, patch: &str, len: usize, operand: usize, tail: usize, named: &str) -> Result<(), Refusal> {
        let row = self.row(patch)?;
        let Form::Patch { to } = &row.form else { return Err(BAD_ROW) };
        let ours = reached(row.rva, to.get(..len).ok_or(BAD_ROW)?, operand, tail).ok_or(BAD_ROW)?;
        if self.base + ours == self.at(named)? { Ok(()) } else { Err(BAD_ROW) }
    }

    fn drop_fade(&self) -> Result<drop_fade::At, Refusal> {
        Ok(drop_fade::At { copy: self.at("drop_constants")?, time: self.at("frame_seconds")? })
    }

    fn water_step(&self) -> Result<water_step::At, Refusal> {
        Ok(water_step::At {
            constants: self.at("water_constants")?,
            passes: self.at("water_passes")?,
            before: self.at("water_before")?,
            most: self.at("water_most_passes")?,
            time: self.at("frame_seconds")?,
        })
    }

    fn rain(&self) -> Result<rain::At, Refusal> {
        Ok(rain::At {
            on_mission: self.at("on_mission")?,
            preset_manager: self.at("preset_manager")?,
            override_type: self.at("override_type")?,
            forced_type: self.at("forced_type")?,
            type_count: self.at("type_count")?,
            types: self.at("types")?,
            prev_type: self.at("prev_type")?,
            next_type: self.at("next_type")?,
            interp: self.at("interp")?,
            rain_level: self.at("rain_level")?,
        })
    }
}

/// Every fix finds all its rows.
fn shape(rows: &[Row<'_>]) -> Result<(), Refusal> {
    let sites = Sites { rows, base: 0 };
    sites.vehicle_lock()?;
    sites.weather()?;
    sites.rain()?;
    sites.reflections()?;
    sites.at("pool_words")?;
    sites.draw_search()?;
    sites.exposure()?;
    sites.unsubscribe("unsubscribe_first")?;
    sites.unsubscribe("unsubscribe_second")?;
    sites.at("script_collect")?;
    sites.reset_pass()?;
    sites.missing_part()?;
    sites.at("broken_half_bone")?;
    sites.record_sets()?;
    sites.at("detail_cameras")?;
    sites.save_wait()?;
    sites.patch_names("hair_box_flag", 7, 3, 0, "sun_shadows")?;
    sites.at("sun_is_traced")?;
    sites.patch_names("shadow_effect", 7, 3, 0, "shadow_effect_now")?;
    sites.patch_names("reset_second_test", 10, 6, 0, "reset_byte")?;
    sites.empty_request()?;
    sites.node_question()?;
    sites.at("no_model_key")?;
    sites.photo_flash()?;
    sites.full_reflections()?;
    sites.water_step()?;
    sites.drop_fade()?;
    sites.lamp_maps()?;
    sites.half_placed()?;
    sites.light_cache()?;
    let writes = |fix: Fix| rows.iter().filter(|row| row.form.writes() && row.fixes.contains(&fix)).count();
    let expected = Fix::ALL.map(|fix| match fix {
        Fix::RainFog | Fix::FullReflections | Fix::NodeLock | Fix::WaterStep => 3,
        Fix::VehicleBuffers | Fix::ReflectionReset | Fix::ExposureWait | Fix::MissingPart | Fix::LateUnsubscribe | Fix::SaveWait | Fix::SharedLampMaps | Fix::HalfPlaced | Fix::ManyDoors | Fix::LightCache => 2,
        Fix::PartList => 4,
        Fix::EarlyStart | Fix::RopeStep => 6,
        // Rows of the script fixes (sites/script-fix-rows.toml).
        Fix::StuntJumps
        | Fix::LostLines
        | Fix::MissionMixups
        | Fix::MinigameControls
        | Fix::FullPicks
        | Fix::StuckMoments => 0,
        Fix::SleepScene
        | Fix::SoftTriggers
        | Fix::HideoutRemark
        | Fix::MiddleLift
        | Fix::ThirdMood
        | Fix::WaterLevel
        | Fix::MovedFurniture
        | Fix::TvCall
        | Fix::WantedLimit
        | Fix::HideoutTalks
        | Fix::SecondGroup
        | Fix::OwnDispute => 0,
        // The same (sites/script-time-rows.toml).
        Fix::ScriptTime | Fix::UnsureTiming | Fix::TiringPrompt => 0,
        _ => 1,
    });
    let whole = Fix::ALL.map(writes) == expected
        && ["fog_prepare", "slot_ensure", "reflections_destroy", "reflections_setup", "weather_update"]
            .iter()
            .all(|name| sites.row(name).is_ok_and(|row| row.form == Form::Detour));
    if whole { Ok(()) } else { Err(BAD_ROW) }
}

/// Installs the fixes of `fixes` that are on in the image loaded at
/// `image_base`, whose measured identity is `observed`.
pub fn install(image_base: usize, observed: &ImageIdentity, fixes: Fixes) -> Result<(), Refusal> {
    let table = SiteTable::parse(ROWS).map_err(|_| BAD_TABLE)?;
    install_table(&table, image_base, observed, fixes)
}

/// [`install`] over a given table: every check before the first write.
pub fn install_table(
    table: &SiteTable,
    image_base: usize,
    observed: &ImageIdentity,
    fixes: Fixes,
) -> Result<(), Refusal> {
    if fixes == Fixes::NONE {
        return Ok(());
    }
    let rows: Vec<Row<'_>> = install::rows(table, observed, &[SEAM], REFUSALS, decode)?;
    shape(&rows)?;
    let used: Vec<&Row<'_>> = rows.iter().filter(|row| row.fixes.iter().any(|fix| fixes.on(*fix))).collect();
    // SAFETY: a caller-supplied loaded image; the span is the row's bytes.
    unsafe { install::live(image_base, used.iter().map(|row| (row.rva, row.bytes)), REFUSALS) }?;
    let sites = Sites { rows: &rows, base: image_base };
    if fixes.on(Fix::RainFog) {
        fog::GETTER.store(sites.at("fog_top_read")?, std::sync::atomic::Ordering::Release);
    }
    if fixes.on(Fix::VehicleBuffers) {
        buffers::LOCK.set(sites.vehicle_lock()?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::EarlyStart) {
        frame_pool::WORDS.set(sites.at("pool_words")?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::MenuIdle) {
        file_type::SEARCH.store(sites.at("file_type_search")?, std::sync::atomic::Ordering::Release);
    }
    if fixes.on(Fix::ReflectionReset) {
        reflections::AT.set(sites.reflections()?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::ExposureWait) {
        exposure::AT.set(sites.exposure()?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::DetailPoints) {
        detail::CAMERAS.set(sites.at("detail_cameras")?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::RecordSets) {
        record_sets::AT.set(sites.record_sets()?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::BrokenHalves) {
        broken_halves::BONE.store(sites.at("broken_half_bone")?, std::sync::atomic::Ordering::Release);
    }
    if fixes.on(Fix::MissingPart) {
        missing_part::AT.set(sites.missing_part()?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::ResetPass) {
        reset_pass::AT.set(sites.reset_pass()?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::ScriptEnd) {
        script_end::COLLECT.store(sites.at("script_collect")?, std::sync::atomic::Ordering::Release);
    }
    if fixes.on(Fix::SaveWait) {
        save_wait::COUNTER.store(sites.save_wait()?, std::sync::atomic::Ordering::Release);
    }
    if fixes.on(Fix::NoModelKey) {
        model_key::KNOWN.store(sites.at("no_model_key")?, std::sync::atomic::Ordering::Release);
    }
    if fixes.on(Fix::PhotoFlash) {
        let [copy, step] = sites.photo_flash()?;
        photo_flash::COPY.store(copy, std::sync::atomic::Ordering::Release);
        photo_flash::STEP.store(step, std::sync::atomic::Ordering::Release);
    }
    if fixes.on(Fix::FullReflections) {
        full_reflections::AT.set(sites.full_reflections()?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::SharedLampMaps) {
        lamp_maps::AT.set(sites.lamp_maps()?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::HalfPlaced) {
        half_placed::AT.set(sites.half_placed()?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::WaterStep) {
        water_step::AT.set(sites.water_step()?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::LightCache) {
        light_cache::AT.set(sites.light_cache()?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::DropFade) {
        drop_fade::AT.set(sites.drop_fade()?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::Weather) {
        weather::AT.set(sites.weather()?).map_err(|_| PATCH_FAILED)?;
    }
    if fixes.on(Fix::DryRain) {
        rain::AT.set(sites.rain()?).map_err(|_| PATCH_FAILED)?;
    }
    let writes: Vec<&Row<'_>> = used.into_iter().filter(|row| row.form.writes()).collect();
    for (index, row) in writes.iter().enumerate() {
        // SAFETY: bytes just compared with the image; the title has not
        // started (the writers refuse otherwise).
        if let Err(refusal) = unsafe { write(&sites, row) } {
            for done in writes[..index].iter().rev() {
                // SAFETY: a row this function wrote, put back.
                unsafe { restore(image_base + done.rva, done.bytes) };
            }
            return Err(refusal);
        }
    }
    let on: Vec<&str> = Fix::ALL
        .into_iter()
        .filter(|fix| fixes.on(*fix) && rows.iter().any(|row| row.fixes.contains(fix)))
        .map(Fix::key)
        .collect();
    tracing::info!(on = on.join(" "), "title-fixes: installed");
    Ok(())
}

/// Writes one row.
///
/// # Safety
/// The row's bytes are in the image mapped at the base of `sites`, whose code
/// does not run yet.
unsafe fn write(sites: &Sites<'_, '_>, row: &Row<'_>) -> Result<(), Refusal> {
    let at = sites.base + row.rva;
    // SAFETY: by this function's contract. The detoured windows are whole
    // instructions without a relative operand, the hooks have the functions'
    // signatures.
    let written = unsafe {
        match (&row.form, row.name) {
            (Form::Patch { to }, _) => patch(at, row.bytes, to),
            (Form::Call { .. }, "node_step_question") => call_stub(at, row.bytes, &node_lock::stub(sites.node_question()?)),
            (Form::Call { .. }, name) => {
                let hook = match name {
                    "fog_top_read" | "fog_bottom_read" => fog::range_owner as *const () as usize,
                    "top_pool_wait" | "bottom_pool_wait" => frame_pool::word as *const () as usize,
                    "file_type_search" => file_type::plain as *const () as usize,
                    "histogram_count" | "histogram_average" => exposure::dispatch as *const () as usize,
                    "script_collect" => script_end::collect as *const () as usize,
                    "broken_half_bone" => broken_halves::bone as *const () as usize,
                    "record_set_add" => record_sets::add as *const () as usize,
                    "half_placed_ready" => half_placed::ready as *const () as usize,
                    "no_model_key" => model_key::known as *const () as usize,
                    "photo_copy" => photo_flash::copy as *const () as usize,
                    "reflection_filter_groups" | "reflection_water_groups" => full_reflections::groups as *const () as usize,
                    "lamp_map_count" | "lamp_map_extra_count" => lamp_maps::count as *const () as usize,
                    "drop_constants" => drop_fade::copy as *const () as usize,
                    "water_constants" => water_step::constants as *const () as usize,
                    "water_passes" => water_step::passes as *const () as usize,
                    "water_before" => water_step::before as *const () as usize,
                    "light_cache_make" => light_cache::make as *const () as usize,
                    _ => return Err(BAD_ROW),
                };
                let old: &[u8; 5] = row.bytes.try_into().map_err(|_| BAD_ROW)?;
                call_site(at, old, hook)
            }
            (Form::Detour, "fog_prepare") => {
                detour(at, row.bytes, &[], fog::prepare as *const () as usize, &fog::PREPARE)
            }
            (Form::Detour, "slot_ensure") => {
                detour(at, row.bytes, &[], buffers::ensure as *const () as usize, &buffers::ENSURE)
            }
            (Form::Detour, "reflections_destroy") => {
                detour(at, row.bytes, &[], reflections::destroy as *const () as usize, &reflections::DESTROY)
            }
            (Form::Detour, "reflections_setup") => {
                detour(at, row.bytes, &[], reflections::setup as *const () as usize, &reflections::SETUP)
            }
            (Form::Detour, "weather_update") => {
                detour(at, row.bytes, &[], super::weather_update as *const () as usize, &WEATHER_UPDATE)
            }
            (Form::Detour, "detail_points_reader") => {
                detour(at, row.bytes, &[], detail::update as *const () as usize, &detail::READER)
            }
            (Form::Detour, "deadly_hit") => {
                detour(at, row.bytes, &[], missing_part::hit as *const () as usize, &missing_part::HIT)
            }
            (Form::Detour, "later_hit") => {
                detour(at, row.bytes, &[], missing_part::later as *const () as usize, &missing_part::LATER)
            }
            (Form::Detour, "reset_pass") => {
                detour(at, row.bytes, &[], reset_pass::states as *const () as usize, &reset_pass::STATES)
            }
            (Form::Detour, "rope_step") => {
                detour(at, row.bytes, &[], rope_step::step as *const () as usize, &rope_step::STEP)
            }
            (Form::Stub, "unsubscribe_first" | "unsubscribe_second") => {
                jump_stub(at, row.bytes, &sites.unsubscribe(row.name)?).map(|_| ())
            }
            (Form::Stub, "draw_search_next") => jump_stub(at, row.bytes, &sites.draw_search()?).map(|_| ()),
            (Form::Stub, "view_corner") => {
                jump_stub(at, row.bytes, &far_jump(view_edges::corner as *const () as usize)).map(|_| ())
            }
            (Form::Stub, "empty_request") => jump_stub(at, row.bytes, &sites.empty_request()?).map(|_| ()),
            (Form::Stub, "reflection_filter_list") => {
                call_stub(at, row.bytes, &full_reflections::stub(full_reflections::list as *const () as usize))
            }
            (Form::Stub, "first_move") => call_stub(at, row.bytes, &first_move::STUB),
            (Form::Stub, "save_wait_begin" | "save_wait_over") => {
                call_stub(at, row.bytes, &far_jump(save_wait::ticks as *const () as usize))
            }
            (Form::Stub, name) => {
                let hook = match name {
                    "rope_air_drag" => rope_step::air as *const () as usize,
                    "rope_wind_push" => rope_step::wind as *const () as usize,
                    "rope_water_drag" => rope_step::water as *const () as usize,
                    "rope_contact_rub" => rope_step::contact as *const () as usize,
                    "rope_age" => rope_step::age as *const () as usize,
                    _ => return Err(BAD_ROW),
                };
                call_stub(at, row.bytes, &far_jump(hook))
            }
            _ => return Err(BAD_ROW),
        }
    };
    written.map_err(|_| PATCH_FAILED)
}

/// Puts `old` back over the bytes a failed install already wrote at `at`.
///
/// # Safety
/// `at` is a site this install wrote, `old.len()` bytes of mapped code.
unsafe fn restore(at: usize, old: &[u8]) {
    // SAFETY: by this function's contract.
    let written = unsafe { std::slice::from_raw_parts(at as *const u8, old.len()) }.to_vec();
    // SAFETY: the bytes just read, replaced by the row's own.
    let _ = unsafe { patch(at, &written, old) };
}

/// Offline audit of the compiled-in rows against `image` (read-only), every
/// fix's whatever the switches.
pub fn audit(image: &[u8], observed: &ImageIdentity) -> crate::audit::Audit {
    let Ok(table) = SiteTable::parse(ROWS) else {
        return crate::audit::Audit::refused("title-fixes", BAD_TABLE);
    };
    crate::audit::run(
        "title-fixes",
        &table,
        image,
        observed,
        &[SEAM],
        REFUSALS,
        decode,
        |row| (row.rva, row.bytes.len(), row.form.writes()),
        shape,
    )
}
