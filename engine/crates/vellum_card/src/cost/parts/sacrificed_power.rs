//! The cost of sacrificing creatures by their total power.

use crate::characteristics::Types;
use crate::cost::{Chosen, Cost, CostAction, CostPart, Measure};
use crate::filter::Filter;
use crate::ids::Zone;

impl CostPart {
    /// "Sacrifice any number of creatures with total power `n` or greater": [`CostPart::crew`]'s
    /// measure of creatures given up. They are sacrificed together, and their powers are added up
    /// as they are on the battlefield just before, negative ones included. Only a cost that an
    /// effect offers as it resolves can be it ([`crate::Effect::MayPay`], [`crate::Effect::Unless`]).
    pub const fn sacrifice_total_power(n: u8) -> CostPart {
        CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
                other: false,
                measure: Measure::TotalPower(n),
            },
        )
    }
}

impl Cost {
    /// What this cost sacrifices, if it is [`CostPart::sacrifice_total_power`] and no mana.
    pub(crate) const fn sacrifices_total_power(&self) -> Option<&Chosen> {
        if let [
            CostPart::Chosen(
                CostAction::Sacrifice,
                chosen @ Chosen {
                    zone: Zone::Battlefield,
                    measure: Measure::TotalPower(1..),
                    ..
                },
            ),
        ] = self.parts()
            && self.mana.is_empty()
        {
            Some(chosen)
        } else {
            None
        }
    }
}
