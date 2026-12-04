//! Cabinet 3: UNDERFIELD, the dig-and-trap tunneler.
//! Design: `docs/cabinets/3-tunneler.md`.
//!
//! Built in slices (#136). This first one is the Field model (`field.rs`),
//! the autopilot (`autopilot.rs`) and the numbers (`tuning.rs`), as plain
//! data with no Bevy systems. Until the next slice makes this module
//! Cabinet 3, `run_and_gun` still plays.

// The model is only used by its tests until the Cabinet's systems drive it.
#![allow(dead_code)]

pub mod autopilot;
pub mod enemies;
pub mod field;
pub mod tuning;

#[cfg(test)]
mod art_tests;
#[cfg(test)]
mod tests;
