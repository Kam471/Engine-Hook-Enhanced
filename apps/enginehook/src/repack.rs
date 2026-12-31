//! `enginehook repack`: what the converted files still hold in the packing of before is
//! packed again, in place ([`enginehook_adapter::dstorage::repack`]). It needs no game folder and no card. A stop
//! at any moment keeps what is done, the game can be played, and the next run goes on.
//! Never beside the game: it takes the same lock.

use std::cell::OnceCell;
use std::sync::Mutex;
use std::time::Instant;

use anyhow::{Context, Result};
use enginehook_adapter::dstorage::piece_store::{convert as pieces, settle as pieces_settle};
use enginehook_adapter::dstorage::repack::{self, How, STOPPED};
use enginehook_adapter::dstorage::texture_store::{settle as textures_settle, stamp};
use enginehook_adapter::title_settings::overlay;
use enginehook_cache::{Codec, GDeflate, Level, Opening, Recheck};
use enginehook_contract::refusal::Refusal;
use enginehook_host::conversion_threads;

use crate::convert::{compact_stage, no_room, tell_disk_full};
use crate::progress::{ALONE, Progress, RECHECK, REPACK, link};

const LABEL: &str = "repack";

pub(crate) fn start(channel: Option<&str>) -> Result<()> {
    crate::prewarm::as_command(None, channel, || crate::play::one_at_a_time().and_then(|()| run()))
}

fn run() -> Result<()> {
    let begun = Instant::now();
    // The launcher's child has no window of its own, and its workers are at low priority.
    enginehook_hle::runtime::stay_at_full_speed();
    let cfg = enginehook_host::Config::load()?;
    // The number of threads is a setting.
    overlay::load(&cfg.settings_dir());
    let cache = cfg.game_data()?;
    let assets = cache.join(enginehook_host::layout::ASSETS);
    let dll_dir = std::env::current_exe()?.parent().context("repack: the product's folder")?.to_path_buf();
    crate::progress::load::folders(&[&cache]);
    crate::progress::stop_if_asked();
    let named = |why: Refusal| anyhow::anyhow!("repack: {}", why.name());
    textures_settle::wait_readable(&assets);
    pieces_settle::wait_readable(&assets);

    let window = OnceCell::new();
    let shown = window.get_or_init(Progress::open);
    shown.stage(REPACK, ALONE);
    let threads = conversion_threads::now(conversion_threads::Phase::Own);
    let last = Mutex::new(Instant::now());
    let count = |what: &str, done: u64, total: u64| {
        shown.progress("", 0, 1, done >> 20, total >> 20);
        // The stdout line: at the start and the end, else once a second.
        if let Ok(mut l) = last.try_lock()
            && (done == 0 || done >= total || l.elapsed().as_secs() >= 1)
        {
            *l = Instant::now();
            println!("{LABEL:<15}  {what}: {} / {} MiB", done >> 20, total >> 20);
        }
    };
    let opening = |store: &str, e: Opening| {
        let Opening::Recheck(e) = e else { return };
        match e {
            Recheck::Begin { entries, bytes } => {
                told!("{LABEL:<15}{store}: the last run did not end, checking {entries} units");
                shown.stage(RECHECK, ALONE);
                count("checking", 0, bytes);
            }
            Recheck::Read { bytes, of, .. } => count("checking", bytes, of),
            Recheck::Done { damaged, .. } => {
                told!("{LABEL:<15}{store}: checked, {damaged} damaged");
                shown.stage(REPACK, ALONE);
            }
        }
    };
    told!("{LABEL:<15}packing the converted files again on {threads} threads; it may be stopped at any time");
    let how = How {
        threads,
        // One codec serves one call at a time.
        codec: &|| GDeflate::load(&dll_dir, 1, Level::Default).map(|codec| Box::new(codec) as Box<dyn Codec>),
        stop: shown.cancel_flag(),
        progress: &|done, total| count("packed", done, total),
        opening: &opening,
    };
    let done = repack::repack(&assets, &how).inspect_err(|r| tell_disk_full(LABEL, *r, &assets)).map_err(named)?;

    let gib = |b: u64| b as f64 / (1u64 << 30) as f64;
    for (store, did) in [("textures", done.textures), ("world", done.world)] {
        told!("{LABEL:<15}{store}: {} units, {:.2} GiB unpacked, {:.2} -> {:.2} GiB stored, {} damaged", did.entries, gib(did.raw), gib(did.before), gib(did.after), did.damaged);
    }
    if done.textures.damaged + done.world.damaged > 0 {
        told!("{LABEL:<15}the damaged units are made again from the game's files at the next start of the game");
    }
    match done.ended {
        None => {}
        Some(STOPPED) => {
            told!("{LABEL:<15}stopped; what is done is kept, the game can be played, and the next run goes on from there");
            std::process::exit(0);
        }
        Some(refusal) => {
            match done.no_room {
                Some((free, needed)) => no_room(LABEL, Some(needed), Some(free)),
                None => tell_disk_full(LABEL, refusal, &assets),
            }
            return Err(named(refusal));
        }
    }
    if stamp::compaction_wanted(&assets) {
        compact_stage("textures", ALONE, &window, |cancel, progress| stamp::compact(&assets, cancel, progress));
    }
    if pieces::compaction_wanted(&assets) {
        compact_stage("pieces", ALONE, &window, |cancel, progress| pieces::compact(&assets, cancel, progress));
    }
    drop(window);
    crate::progress::stop_if_asked();
    link::finish(true);
    told!("{LABEL:<15}done in {:.1} s", begun.elapsed().as_secs_f64());
    Ok(())
}
