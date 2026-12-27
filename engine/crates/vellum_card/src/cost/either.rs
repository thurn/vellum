//! What a choice of costs chooses among, and a choice between a sacrifice and mana, offered as an
//! effect resolves.

use super::{Chosen, Cost, CostAction, CostPart, Measure};
use crate::ids::Zone;
use crate::mana::ManaCost;

impl CostPart {
    /// The costs a [`CostPart::OneOf`] chooses among, or none for any other part.
    pub const fn alternatives(&self) -> &'static [Cost] {
        match self {
            Self::OneOf(costs) => costs,
            Self::This(_)
            | Self::Chosen(..)
            | Self::Loyalty(_)
            | Self::LoyaltyX
            | Self::Life(_)
            | Self::LifeFor(_)
            | Self::LifeX
            | Self::GenericFor(_)
            | Self::ManaForOthersInGraveyard(_)
            | Self::DiscardHand
            | Self::PayCounters(..)
            | Self::PayCountersFor(..)
            | Self::PayCountersX(_)
            | Self::Mill(_)
            | Self::Choose(_)
            | Self::Materials(_)
            | Self::DiscardAtRandom(_)
            | Self::SpendOnlyOnX(_)
            | Self::ItsManaCost
            | Self::PaidCardManaCost
            | Self::GenericMana(_)
            | Self::Granter(_)
            | Self::Behold(_) => &[],
        }
    }
}

impl Cost {
    /// The two ways of "you may sacrifice a Food or pay {2}{W}", where this cost is that choice
    /// and nothing more: what the permanent to sacrifice must be, and the mana. The mana is not
    /// zero and has no {X} and no Phyrexian symbol. An effect offers such a cost as it resolves
    /// ([CR 118.12]): "The action [do something] is a cost, paid when the spell or ability
    /// resolves."
    ///
    /// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
    #[must_use]
    pub const fn sacrifice_or_mana(&self) -> Option<(Chosen, ManaCost)> {
        let [CostPart::OneOf([first, second])] = self.parts() else {
            return None;
        };
        let (sacrifice, pay) = if first.parts().is_empty() {
            (second, first)
        } else {
            (first, second)
        };
        let [CostPart::Chosen(CostAction::Sacrifice, chosen)] = sacrifice.parts() else {
            return None;
        };
        if !matches!(
            chosen,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::Count(1),
                ..
            }
        ) || !self.mana.is_empty()
            || !sacrifice.mana.is_empty()
            || !pay.parts().is_empty()
            || pay.mana.is_empty()
            || pay.mana.x > 0
            || pay.mana.hybrid.phyrexian() > 0
        {
            return None;
        }
        Some((*chosen, pay.mana))
    }
}
