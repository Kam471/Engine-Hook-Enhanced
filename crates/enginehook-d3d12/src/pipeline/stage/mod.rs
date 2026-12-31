//! The stages of a pipeline: a console shader translated once, and
//! kept in memory and on disk.

pub(super) mod emit_panic;
pub(super) mod inflight;
pub(super) mod mesh_memo;
pub(super) mod own_rows;
pub(super) mod savings;
pub(super) mod stage_key;
pub(super) mod stage_refusal;
pub(super) mod stage_store;
pub(super) mod stages;
pub(super) mod translate;
pub(super) mod translator;
