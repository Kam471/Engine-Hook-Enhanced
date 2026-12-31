//! Measuring build only: the options of `benchmark` that make the run an A/B
//! trial (`enginehook_telemetry::ab`),
//! and `--switch`, which `play` takes too.

use std::time::Duration;

use anyhow::{Result, ensure};
use enginehook_telemetry::ab;

#[derive(clap::Args, Clone, Debug)]
pub(crate) struct Options {
    /// The switch to turn, as its place in the code names it. With it the
    /// camera stands after the warm-up and no benchmark result is written. A
    /// switch that is a size takes its limit in KiB or `all`, `name=256`; with up
    /// to three, `name=256,1024,all`, the run has a side for each beside off.
    #[arg(long = "ab")]
    name: Option<String>,
    /// `--switch`: beside `--ab` held under both sides. Without `--ab` the run is one side of a comparison between
    /// flights; the camera flies unless `--ab-hold` is given.
    #[command(flatten)]
    held: Held,
    /// The same thing against itself: the switch is never turned.
    #[arg(long = "ab-same")]
    same: bool,
    /// Frames of a block.
    #[arg(long = "ab-block", default_value_t = 40)]
    block: u32,
    /// Frames at each block's start that are not counted.
    #[arg(long = "ab-skip", default_value_t = 10)]
    skip: u32,
    /// Quartets of blocks (A B B A, then B A A B); with more sides, groups of
    /// two blocks a side (A B C C B A, then the other orders).
    #[arg(long = "ab-quartets", default_value_t = 100)]
    quartets: u32,
    /// The engine passes (comma between) whose GPU time is kept per frame: a
    /// marker value in hexadecimal, or `phase:<n>` for what that render phase
    /// does outside every marker, both as `gpu-passes.tsv` names them.
    #[arg(long = "ab-pass", value_delimiter = ',')]
    passes: Vec<enginehook_telemetry::ab::Pass>,
    /// Names of counters (comma between) whose events are kept per block.
    #[arg(long = "ab-count", value_delimiter = ',')]
    counters: Vec<String>,
    /// Seconds along the benchmark's route at which the camera stands.
    #[arg(long = "ab-hold")]
    hold: Option<f32>,
    /// The camera flies the route again and again instead of standing: for
    /// what comes with new places (slow frames while the world streams in).
    #[arg(long = "ab-fly", conflicts_with = "hold")]
    fly: bool,
}

/// Switches held for a whole run, of `benchmark` and of `play`.
#[derive(clap::Args, Clone, Debug, Default)]
pub(crate) struct Held {
    /// Switches held at one value for the whole run, from before the title
    /// plays: `name=on` or `name=off` (a size: `name=256`, `name=all`), comma between; `--switch base` holds none.
    #[arg(long = "switch", value_delimiter = ',', value_parser = fixed)]
    fixed: Vec<Option<(String, u32)>>,
}

impl Held {
    fn switches(&self) -> Vec<(String, u32)> {
        self.fixed.iter().flatten().cloned().collect()
    }

    /// `play`: holds them, with no plan. Nothing turns, no frame is told apart
    /// and no `ab-*.tsv` is written.
    pub(crate) fn hold(&self) {
        let fixed = self.switches();
        if fixed.is_empty() {
            return;
        }
        for (name, value) in &fixed {
            tracing::info!(name, value = %ab::size_text(*value), "a switch held for the whole run");
        }
        ab::set(ab::Trial {
            name: "fixed".to_owned(),
            sizes: Vec::new(),
            same: true,
            block: 1,
            skip: 0,
            quartets: 0,
            passes: Vec::new(),
            counters: Vec::new(),
            hold: None,
            fixed,
        });
    }
}

fn fixed(text: &str) -> Result<Option<(String, u32)>, String> {
    let (name, value) = match text.split_once('=') {
        None if text == "base" => return Ok(None),
        Some((name, value)) if !name.is_empty() => (name, value),
        _ => return Err(format!("`{text}` is not name=on, name=off or base")),
    };
    let on = match value {
        "off" => 0,
        size if ab::SIZES.contains(&name) => size_of(size)?,
        "on" => 1,
        _ => return Err(format!("`{text}` is not {name}=on or {name}=off")),
    };
    Ok(Some((name.to_owned(), on)))
}

/// A limit in KiB, or `all`.
fn size_of(text: &str) -> Result<u32, String> {
    match text.parse() {
        _ if text == "all" => Ok(ab::ALL),
        Ok(size) if size > 0 => Ok(size),
        _ => Err(format!("`{text}` is not a size in KiB or `all`")),
    }
}

/// The switch `--ab` names, and its sizes when it is one.
fn turned(text: &str) -> Result<(String, Vec<u32>), String> {
    let (name, sizes) = text.split_once('=').map_or((text, None), |(name, sizes)| (name, Some(sizes)));
    if let Some(one) = name.split('+').find(|one| ab::AT_START.contains(one)) {
        return Err(format!("`{one}` is read once, at the start: hold it with --switch {one}=off"));
    }
    let sized = name.split('+').any(|one| ab::SIZES.contains(&one));
    match sizes {
        None if sized => Err(format!("`{name}` is a size: {name}=256 or {name}=256,all")),
        None => Ok((name.to_owned(), Vec::new())),
        Some(_) if !sized => Err(format!("`{name}` is on or off, it takes no size")),
        Some(sizes) => {
            let sizes = sizes.split(',').map(size_of).collect::<Result<Vec<_>, _>>()?;
            if sizes.len() > ab::MOST_SIZES {
                return Err("a run has four sides at the most: off and three sizes".to_owned());
            }
            Ok((name.to_owned(), sizes))
        }
    }
}

impl Options {
    /// Names the run's trial, if the options ask for one.
    pub(super) fn set(&self) -> Result<()> {
        let held = self.held.switches();
        let (name, sizes) = match (self.name.clone(), self.held.fixed.is_empty()) {
            (Some(name), _) => turned(&name).map_err(anyhow::Error::msg)?,
            (None, false) => ("fixed".to_owned(), Vec::new()),
            (None, true) => {
                ensure!(!self.same, "--ab-same needs --ab <name>: the name the files carry");
                return Ok(());
            }
        };
        let fixed_run = self.name.is_none();
        if let Some((held, _)) = held.iter().find(|(held, _)| name.split('+').any(|one| one == held)) {
            anyhow::bail!("`{held}` cannot be turned by --ab and held by --switch");
        }
        ensure!(self.block > self.skip, "--ab-block must be more than --ab-skip");
        ensure!(self.quartets >= 2 && self.quartets % 2 == 0, "--ab-quartets must be even: the order is balanced over pairs");
        let sides = 1 + sizes.len().max(1) as u32;
        let orders = ab::orders(sides).len() as u32;
        ensure!(self.quartets % orders == 0, "--ab-quartets must be a multiple of {orders} with {sides} sides: each group has one of their orders");
        ensure!(u64::from(self.quartets) * u64::from(ab::group(sides)) * u64::from(self.block) <= 4_000_000, "the plan is longer than 4 million frames");
        ensure!(self.hold.is_none_or(|at| (0.0..=60.0).contains(&at)), "--ab-hold is a second of the 60 s route");
        // A trial stands 20 s along the route unless told; a flight with held switches flies.
        let stand = if self.fly { None } else { self.hold.or((!fixed_run).then_some(20.0)) };
        ab::set(ab::Trial {
            name,
            sizes,
            same: self.same || fixed_run,
            block: self.block,
            skip: self.skip,
            quartets: self.quartets,
            passes: self.passes.clone(),
            counters: self.counters.clone(),
            hold: stand.map(Duration::from_secs_f32),
            fixed: held,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_told_from_switches() {
        assert_eq!(turned("job-spin-off"), Ok(("job-spin-off".into(), vec![])));
        assert_eq!(turned("storage-blocks=256,all"), Ok(("storage-blocks".into(), vec![256, ab::ALL])));
        assert_eq!(turned("storage-blocks=256,1024,all").map(|t| t.1), Ok(vec![256, 1024, ab::ALL]));
        assert_eq!(turned("storage-blocks=64"), Ok(("storage-blocks".into(), vec![64])));
        for wrong in ["storage-blocks", "storage-blocks=0", "storage-blocks=x", "storage-blocks=1,2,3,4", "job-spin-off=3", "storage-metacommand"] {
            assert!(turned(wrong).is_err(), "{wrong}");
        }
        assert_eq!(fixed("base"), Ok(None));
        assert_eq!(fixed("a=on"), Ok(Some(("a".into(), 1))));
        assert_eq!(fixed("storage-blocks=all"), Ok(Some(("storage-blocks".into(), ab::ALL))));
        assert_eq!(fixed("storage-blocks=off"), Ok(Some(("storage-blocks".into(), 0))));
        for wrong in ["a", "a=2", "=on", "storage-blocks=on"] {
            assert!(fixed(wrong).is_err(), "{wrong}");
        }
    }
}
