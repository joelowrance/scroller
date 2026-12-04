//! The Hero's Power-ups in Cabinet 3 (`docs/cabinets/3-tunneler.md`,
//! "Power-ups"): Drill and Props levels and the Ward. They sit in the soil
//! at fixed spots and are taken by digging the tile.
//!
//! The state lives in `Session.power_ups` as JSON, as in the other Cabinets:
//! `{ "drill": 0, "props": 0, "ward": false }`.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::field::PowerUpKind;
use super::tuning::TunnelerTuning;
use crate::audio::Sfx;
use crate::screens::hud::{PowerUpReadout, PowerUpSlot};

impl PowerUpKind {
    pub fn letter(self) -> char {
        match self {
            PowerUpKind::Drill => 'D',
            PowerUpKind::Props => 'P',
            PowerUpKind::Ward => 'W',
        }
    }

    /// The chirp when it is taken. Stand-ins from the old Cabinet 3 until
    /// the audio slice (S5) voices them.
    pub fn sfx(self) -> Sfx {
        match self {
            PowerUpKind::Drill => Sfx::PowerUpHustle,
            PowerUpKind::Props => Sfx::PowerUpFlare,
            PowerUpKind::Ward => Sfx::PowerUpWard,
        }
    }
}

/// What taking a Power-up did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Collected {
    Upgraded,
    /// It was already at its maximum: a medal instead.
    Medal,
}

/// Everything the Hero has taken this Cabinet.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PowerUps {
    pub drill: u32,
    pub props: u32,
    pub ward: bool,
}

impl PowerUps {
    /// Reads `Session.power_ups`. Null (a new Cabinet) or anything unreadable
    /// gives the fresh state; what is read is clamped to the limits.
    pub fn from_session(value: &serde_json::Value, t: &TunnelerTuning) -> Self {
        let read: Self = serde_json::from_value(value.clone()).unwrap_or_default();
        Self {
            drill: read.drill.min(t.power_up.drill_max),
            props: read.props.min(t.power_up.props_max),
            ward: read.ward,
        }
    }

    pub fn to_json(self) -> serde_json::Value {
        serde_json::to_value(self).expect("PowerUps always serializes")
    }

    pub fn collect(&mut self, kind: PowerUpKind, t: &TunnelerTuning) -> Collected {
        let raised = match kind {
            PowerUpKind::Drill if self.drill < t.power_up.drill_max => {
                self.drill += 1;
                true
            }
            PowerUpKind::Props if self.props < t.power_up.props_max => {
                self.props += 1;
                true
            }
            PowerUpKind::Drill | PowerUpKind::Props => false,
            PowerUpKind::Ward => !std::mem::replace(&mut self.ward, true),
        };
        if raised {
            Collected::Upgraded
        } else {
            Collected::Medal
        }
    }

    /// Props the Hero carries into a Field.
    pub fn props_per_field(self, t: &TunnelerTuning) -> u32 {
        t.prop.per_field + self.props
    }

    /// The HUD's Power-up readout, in capsule order.
    pub fn readout(&self, t: &TunnelerTuning) -> PowerUpReadout {
        PowerUpReadout(vec![
            PowerUpSlot::levels('D', self.drill, t.power_up.drill_max),
            PowerUpSlot::levels('P', self.props, t.power_up.props_max),
            PowerUpSlot::flag('W', self.ward),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_cap_and_then_pay_a_medal() {
        let t = TunnelerTuning::default();
        let mut p = PowerUps::default();
        assert_eq!(p.collect(PowerUpKind::Drill, &t), Collected::Upgraded);
        assert_eq!(p.collect(PowerUpKind::Drill, &t), Collected::Upgraded);
        assert_eq!(p.collect(PowerUpKind::Drill, &t), Collected::Medal);
        assert_eq!(p.drill, 2);
        assert_eq!(p.collect(PowerUpKind::Ward, &t), Collected::Upgraded);
        assert_eq!(p.collect(PowerUpKind::Ward, &t), Collected::Medal);
        p.collect(PowerUpKind::Props, &t);
        assert_eq!(p.props_per_field(&t), 3);
    }

    #[test]
    fn the_session_round_trips_and_is_clamped() {
        let t = TunnelerTuning::default();
        let p = PowerUps {
            drill: 1,
            props: 2,
            ward: true,
        };
        assert_eq!(PowerUps::from_session(&p.to_json(), &t), p);
        assert_eq!(
            PowerUps::from_session(&serde_json::Value::Null, &t),
            PowerUps::default()
        );
        let wild = serde_json::json!({ "drill": 9, "props": 9 });
        let read = PowerUps::from_session(&wild, &t);
        assert_eq!((read.drill, read.props), (2, 2));
        // Another Cabinet's state (a gun level) reads as fresh.
        let other = serde_json::json!({ "gun": 3 });
        assert_eq!(PowerUps::from_session(&other, &t), PowerUps::default());
    }
}
