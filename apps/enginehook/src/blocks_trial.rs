//! `enginehook blocks-trial`: the units an earlier flight loaded, or all, stored in
//! blocks in a folder of their own for a trial. The
//! game data is only read. It may be stopped at any time and run again: it goes on
//! where it was. At the priority of its caller.

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Context, Result};
use enginehook_adapter::dstorage::blocks_trial::{Work, Written, make};
use enginehook_cache::{Codec, GDeflate, Level};
use enginehook_contract::refusal::Refusal;

pub(crate) fn run(trace: Option<&Path>, assets: &Path, game: &Path, out: &Path, threads: usize, dll_dir: Option<PathBuf>) -> Result<()> {
    let begun = Instant::now();
    let dll_dir = match dll_dir {
        Some(dir) => dir,
        None => std::env::current_exe()?.parent().context("blocks-trial: the product's folder")?.to_path_buf(),
    };
    let progress = |store: &str, done: usize, all: usize| println!("blocks-trial  {store}  {done} / {all}");
    let named = |why: Refusal| anyhow::anyhow!("blocks-trial: {}", why.name());
    // One codec serves one call at a time.
    let codec = |_| GDeflate::load(&dll_dir, 1, Level::Default).map(|codec| Box::new(codec) as Box<dyn Codec>);
    let gdeflate = (0..threads.max(1)).map(codec).collect::<Result<Vec<_>, _>>().map_err(named)?;
    let made = make(&Work { trace, assets, game, out, gdeflate: &gdeflate }, &progress).map_err(named)?;
    let gib = |bytes: u64| bytes as f64 / f64::from(1 << 30);
    let told = |name: &str, w: Written| {
        println!("blocks-trial  {name}: {} units, {:.2} GiB unpacked, GDeflate {:.2}, blocks {:.2}; written now {}, {} of them reordered", w.units, gib(w.raw), gib(w.gdeflate), gib(w.blocks), w.now, w.reordered);
    };
    told("textures", made.textures);
    told("world", made.world);
    println!("blocks-trial  the game names {} BC1 units; done in {:.0} s", made.bc1, begun.elapsed().as_secs_f64());
    if let Some(asked) = made.asked {
        let found = made.textures.units + made.world.units;
        println!("blocks-trial  {asked} units in the trace, {found} in the stores");
        if found * 100 < asked as u64 * 98 {
            println!("blocks-trial  units of the trace are in no store: it is of other stores, and a flight with this folder will not count, or of a trial's flight, whose loads from the folder are no units of the stores");
        }
    }
    Ok(())
}
