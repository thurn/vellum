//! The X a cost has its player announce, and the parts of the cost that X is paid with.

use super::{Chosen, Cost, CostAction, CostPart, Measure, kinds};
use crate::counter::CounterKind;

impl Cost {
    /// Whether an ability with this cost has its controller announce X: an {X} in its mana,
    /// "Pay X life" ([`CostPart::LifeX`]), "Pay X {E}" ([`CostPart::PayCountersX`]), or a part paid with exactly X objects
    /// ([`Measure::ExactlyX`]). An X that a chosen object settles is the ability's to say
    /// ([`crate::Ability::x_from_cost`]).
    #[inline]
    pub fn announces_x(&self) -> bool {
        self.mana.x > 0
            || self.pays_x_life()
            || self.pays_x_counters().is_some()
            || self.exactly_x().is_some()
    }

    /// Whether a part is "Pay X life" ([`CostPart::LifeX`]).
    #[inline]
    pub const fn pays_x_life(&self) -> bool {
        self.kinds & kinds::OTHER != 0 && self.has_life_x()
    }

    /// The kind of the player's own counters that a part takes X of, as "Pay X {E}" does
    /// ([`CostPart::PayCountersX`]).
    #[inline]
    pub const fn pays_x_counters(&self) -> Option<CounterKind> {
        if self.kinds & kinds::OTHER == 0 {
            return None;
        }
        self.x_counters()
    }

    const fn x_counters(&self) -> Option<CounterKind> {
        let mut i = 0;
        while i < self.parts.len() {
            if let CostPart::PayCountersX(kind) = self.parts[i] {
                return Some(kind);
            }
            i += 1;
        }
        None
    }

    const fn has_life_x(&self) -> bool {
        let mut i = 0;
        while i < self.parts.len() {
            if matches!(self.parts[i], CostPart::LifeX) {
                return true;
            }
            i += 1;
        }
        false
    }

    /// The part paid with exactly X objects ([`Measure::ExactlyX`]), if it has one.
    #[inline]
    pub fn exactly_x(&self) -> Option<(CostAction, &'static Chosen)> {
        if !self.chooses() {
            return None;
        }
        self.parts.iter().find_map(|part| match part {
            CostPart::Chosen(action, chosen) if chosen.measure == Measure::ExactlyX => {
                Some((*action, chosen))
            }
            CostPart::This(_)
            | CostPart::Chosen(..)
            | CostPart::Loyalty(_)
            | CostPart::Life(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::OneOf(_)
            | CostPart::DiscardHand
            | CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::Mill(_)
            | CostPart::Choose(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::ItsManaCost
            | CostPart::Granter(_)
            | CostPart::Behold(_) => None,
        })
    }
}
