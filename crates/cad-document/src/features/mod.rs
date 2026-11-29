//! Features, generated parts, face and edge references, and the rebuild that turns them into bodies.
pub mod feature;
pub mod part;
pub mod rebuild;
pub(crate) mod rebuild_blend;
pub(crate) mod rebuild_draft;
pub(crate) mod rebuild_pattern;
pub(crate) mod rebuild_shell;
pub(crate) mod rebuild_sweep;
pub(crate) mod rebuild_walls;
pub(crate) mod refs;

#[cfg(test)]
mod part_feature_tests;
#[cfg(test)]
mod pattern_feature_tests;
#[cfg(test)]
mod shell_feature_tests;
#[cfg(test)]
mod sweep_feature_tests;
