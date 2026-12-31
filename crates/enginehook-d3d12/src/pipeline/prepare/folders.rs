//! Where the pipelines' files are in the game data folder `root`
//! (`enginehook_host::layout`): the translated shaders with the pipelines'
//! logs in `assets/shaders`, what is prepared for the driver in `compiled`.

use std::path::{Path, PathBuf};

use enginehook_host::layout;

use super::super::stage::stage_store;

/// The folder of the shader store, and of the lists of programs beside it.
pub(in crate::pipeline) fn shaders(root: &Path) -> PathBuf {
    layout::shaders(root)
}

/// The pipeline store: the sets of translated stages and the pipelines' logs.
pub(in crate::pipeline) fn store(root: &Path) -> PathBuf {
    stage_store::folder(&shaders(root))
}

/// The folder of [`layout::PIPELINES`].
pub(in crate::pipeline) fn compiled(root: &Path) -> PathBuf {
    layout::compiled(root)
}

/// The lists of pipelines of earlier versions, and the added ones.
pub(in crate::pipeline) fn lists(root: &Path) -> PathBuf {
    compiled(root).join(layout::PIPELINE_LISTS)
}
