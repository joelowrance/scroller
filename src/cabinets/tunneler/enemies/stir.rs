//! The Stir (`docs/cabinets/3-tunneler.md`, "The Stir"): after
//! `tunneler.field.stir_seconds` in a Field the Static stirs. Every enemy
//! moves `stir_speed_factor` faster and every Sleeper wakes, until the Field
//! is cleared. It runs off the Field clock, which a lost life doesn't reset.

use crate::cabinets::tunneler::tuning::FieldTuning;

/// Whether the Field has stirred after `seconds` on its clock.
pub fn stirred(seconds: f32, t: &FieldTuning) -> bool {
    seconds >= t.stir_seconds
}

/// Whether the clock passed the Stir between `before` and `after`: the
/// moment for the pulse, the warning sound and waking the Sleepers.
pub fn stirs_now(before: f32, after: f32, t: &FieldTuning) -> bool {
    !stirred(before, t) && stirred(after, t)
}

/// The enemies' speed factor at `seconds` on the clock.
pub fn speed_factor(seconds: f32, t: &FieldTuning) -> f32 {
    if stirred(seconds, t) {
        t.stir_speed_factor
    } else {
        1.0
    }
}
