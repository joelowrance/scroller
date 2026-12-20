//! The Blowout as plain data (`docs/cabinets/3-arena.md`, "The Blowout"):
//! B sets off a ring that grows from where the Hero stood, hurting every
//! enemy it reaches once; the meter recharges slowly, each Stray saved
//! half-fills it, and it's full at the start of every arena and after
//! every respawn.

use bevy::math::Vec2;

use super::tuning::ArenaTuning;

/// The ring, growing.
#[derive(Clone, Debug, PartialEq)]
pub struct Ring {
    pub at: Vec2,
    /// Seconds since it went off.
    pub age: f32,
    /// The enemies it has already hurt.
    pub hit: Vec<u32>,
}

impl Ring {
    /// How far it has grown.
    pub fn radius(&self, t: &ArenaTuning) -> f32 {
        let grow = t.blowout.grow_seconds.max(1e-6);
        t.blowout.radius * (self.age / grow).min(1.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Blowout {
    /// 0 (empty) to 1 (full: B sets it off).
    pub meter: f32,
    pub ring: Option<Ring>,
    /// B was held last step: a press is B going down.
    held: bool,
}

impl Default for Blowout {
    fn default() -> Self {
        Self {
            meter: 1.0,
            ring: None,
            held: false,
        }
    }
}

/// What B did this step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pressed {
    Nothing,
    /// Full: the ring goes off.
    Fired,
    /// Not full: a dry click.
    Dry,
}

impl Blowout {
    pub fn is_full(&self) -> bool {
        self.meter >= 1.0
    }

    /// Fills it, as at a new arena or a respawn.
    pub fn refill(&mut self) {
        self.meter = 1.0;
    }

    /// Adds `amount` of a meter; returns whether that filled it.
    pub fn charge(&mut self, amount: f32) -> bool {
        let was = self.is_full();
        self.meter = (self.meter + amount).min(1.0);
        !was && self.is_full()
    }

    /// B's state this step, with the Hero at `at`.
    pub fn press(&mut self, held: bool, at: Vec2) -> Pressed {
        let down = held && !self.held;
        self.held = held;
        if !down {
            return Pressed::Nothing;
        }
        if !self.is_full() {
            return Pressed::Dry;
        }
        self.meter = 0.0;
        self.ring = Some(Ring {
            at,
            age: 0.0,
            hit: Vec::new(),
        });
        Pressed::Fired
    }

    /// Grows the ring (gone once fully grown); returns the ring to hurt
    /// with this step, if any.
    pub fn grow(&mut self, h: f32, t: &ArenaTuning) -> Option<&mut Ring> {
        let done = self
            .ring
            .as_ref()
            .is_some_and(|r| r.age >= t.blowout.grow_seconds);
        if done {
            self.ring = None;
        }
        let ring = self.ring.as_mut()?;
        ring.age += h;
        Some(ring)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_when_full_fires_and_empties_the_meter() {
        let mut b = Blowout::default();
        assert!(b.is_full(), "full at the start");
        assert_eq!(b.press(true, Vec2::ZERO), Pressed::Fired);
        assert_eq!(b.meter, 0.0);
        assert_eq!(
            b.press(true, Vec2::ZERO),
            Pressed::Nothing,
            "held, not pressed"
        );
        b.press(false, Vec2::ZERO);
        assert_eq!(b.press(true, Vec2::ZERO), Pressed::Dry);
    }

    #[test]
    fn the_ring_grows_to_its_radius_in_its_time_then_goes() {
        let t = ArenaTuning::default();
        let mut b = Blowout::default();
        b.press(true, Vec2::ZERO);
        let r = b.grow(t.blowout.grow_seconds / 2.0, &t).unwrap().radius(&t);
        assert!((r - t.blowout.radius / 2.0).abs() < 1e-3);
        let r = b.grow(t.blowout.grow_seconds, &t).unwrap().radius(&t);
        assert_eq!(r, t.blowout.radius);
        assert!(b.grow(0.01, &t).is_none());
    }

    #[test]
    fn a_charge_reports_filling_once() {
        let mut b = Blowout {
            meter: 0.6,
            ..Blowout::default()
        };
        assert!(b.charge(0.5));
        assert_eq!(b.meter, 1.0);
        assert!(!b.charge(0.5), "already full");
    }
}
