//! What the driver compiled while the title played is prepared before the next
//! start, with the preparation's progress shown.
//!
//! A mark says that a walk ended, not that nothing was asked for after it. The game is
//! ended from outside or stops, and the driver may not have saved the last of what it
//! compiled. So when the prepared log names more than [`FEW`] such pipelines
//! ([`Prepared::made_in_play`]) beyond those the last preparation could not take over, a
//! walk is asked for. Each one the walk makes counts as made from then on. What stays (a
//! pipeline that is not in the list, or that the driver refuses) is counted once the
//! preparation ended, in a file beside the mark, so it does not prepare at every start.
//!
//! From EngineHook Revamped 0.1.3 (Volteone, GPL-3.0-or-later).

use std::path::Path;

use enginehook_cache::pipeline_logs::Prepared;
use enginehook_cache::{Sealed, read_sealed, write_sealed};

/// The file's extension.
pub(in crate::pipeline) const PLAYED: &str = "played";
/// The tag of the file: this layout of its bytes.
const TAG: u64 = 1;
/// So many are left to the driver's own cache: no start waits for them.
const FEW: u64 = 16;

/// What the last preparation left, by the file `beside` its mark; 0 without one.
fn left(beside: &Path) -> u64 {
    match read_sealed(&beside.with_extension(PLAYED), TAG) {
        Ok(Sealed::Payload(bytes)) => bytes.try_into().map_or(0, u64::from_le_bytes),
        _ => 0,
    }
}

/// How many pipelines a preparation would take over from play, when it is worth one.
pub(super) fn due(beside: &Path, prepared: &Prepared) -> Option<u64> {
    let news = (prepared.made_in_play() as u64).saturating_sub(left(beside));
    (news > FEW).then_some(news)
}

/// A preparation ended with `prepared` on record: what it left counts no more.
pub(super) fn settle(beside: &Path, prepared: &Prepared) -> std::io::Result<()> {
    let now = prepared.made_in_play() as u64;
    if now == left(beside) {
        return Ok(());
    }
    write_sealed(&beside.with_extension(PLAYED), TAG, &now.to_le_bytes()).map_err(|refusal| std::io::Error::other(refusal.name()))
}

#[cfg(test)]
#[path = "tests/played.rs"]
mod tests;
