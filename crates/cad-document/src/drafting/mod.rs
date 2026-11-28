//! Sketches and what their entities use: constraints, groups, line types, dimension links, openings and blocks.
pub mod block;
pub mod constraints;
pub(crate) mod dimlink;
pub(crate) mod group;
pub mod linetype;
pub(crate) mod openings;
pub mod sketch;

#[cfg(test)]
mod constraint_expr_tests;
#[cfg(test)]
mod constraint_tests;
#[cfg(test)]
mod construction_tests;
#[cfg(test)]
mod dimlink_tests;
#[cfg(test)]
mod group_tests;
#[cfg(test)]
mod hatch_tests;
