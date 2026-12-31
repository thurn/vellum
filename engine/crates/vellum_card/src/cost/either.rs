//! What a choice of costs chooses among, and a choice between a sacrifice and mana or life, or
//! between several payments of mana, offered as an effect resolves.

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
            | Self::ManaForEach(..)
            | Self::DiscardHand
            | Self::GetPoison(_)
            | Self::StickerKicker
            | Self::RevealHand
            | Self::PayCounters(..)
            | Self::PayCountersFor(..)
            | Self::PayCountersX(_)
            | Self::Mill(_)
            | Self::ExileTop(_)
            | Self::ExileTopOfGraveyard { .. }
            | Self::Choose(_)
            | Self::Materials(_)
            | Self::DiscardAtRandom(_)
            | Self::DiscardAtRandomX
            | Self::RollDie(_)
            | Self::SpendOnlyOnXColors(_)
            | Self::SpendOnlyOnX(_)
            | Self::ItsManaCost
            | Self::OpponentGainsLife(_)
            | Self::EachOtherPlayerGainsLife(_)
            | Self::TargetOpponentDraws(_)
            | Self::ManaCostOf(_)
            | Self::PaidCardManaCost
            | Self::GenericMana(_)
            | Self::Granter(_)
            | Self::UnattachFromSource(_)
            | Self::Behold(_)
            | Self::BeholdAndExile(_)
            | Self::BeholdMany { .. } => &[],
        }
    }
}

impl Cost {
    /// The ways of "unless that player sacrifices a creature of their choice or pays 3 life",
    /// where this cost is that choice and nothing more, and what the permanent to sacrifice must
    /// be. The ways are in the card's order. Only an [`crate::Effect::Unless`] takes it.
    #[must_use]
    pub const fn sacrifice_or_life(&self) -> Option<(&'static [Cost], Chosen)> {
        let [CostPart::OneOf(ways)] = self.parts() else {
            return None;
        };
        let ways: &'static [Cost] = ways;
        let [first, second] = ways else {
            return None;
        };
        let (sacrifice, life) = if matches!(first.parts(), [CostPart::Life(_)]) {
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
                other: false,
                ..
            }
        ) || !matches!(life.parts(), [CostPart::Life(1..)])
            || !self.mana.is_empty()
            || !sacrifice.mana.is_empty()
            || !life.mana.is_empty()
        {
            return None;
        }
        Some((ways, *chosen))
    }

    /// The ways of "you may pay {G}, {W}, or {U}", where this cost is that choice and nothing more,
    /// in the card's order. Each is mana, not zero, with no {X} and no Phyrexian symbol, and no
    /// two are the same mana, which would be no choice. An effect
    /// offers such a cost as it resolves, and its player pays at most one of them ([CR 118.12]):
    /// "The action [do something] is a cost, paid when the spell or ability resolves."
    ///
    /// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
    #[must_use]
    pub const fn mana_choice(&self) -> Option<&'static [Cost]> {
        let [CostPart::OneOf(ways)] = self.parts() else {
            return None;
        };
        let ways: &'static [Cost] = ways;
        if !self.mana.is_empty() || ways.len() < 2 {
            return None;
        }
        let mut way = 0;
        while way < ways.len() {
            let pay = &ways[way];
            if !pay.parts().is_empty()
                || pay.mana.is_empty()
                || pay.mana.x > 0
                || pay.mana.hybrid.phyrexian() > 0
            {
                return None;
            }
            let mut earlier = 0;
            while earlier < way {
                if ways[earlier].mana.is_same_as(&pay.mana) {
                    return None;
                }
                earlier += 1;
            }
            way += 1;
        }
        Some(ways)
    }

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

    /// The two ways of "That player may pay {R}{R} or 2 life", where this cost is that choice and
    /// nothing more: the mana and the life. The mana is not zero and has no {X} and no Phyrexian
    /// symbol. An effect offers such a cost as it resolves ([CR 118.12]): "The action [do
    /// something] is a cost, paid when the spell or ability resolves."
    ///
    /// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
    #[must_use]
    pub const fn life_or_mana(&self) -> Option<(u8, ManaCost)> {
        let [CostPart::OneOf([first, second])] = self.parts() else {
            return None;
        };
        let (life, pay) = if first.parts().is_empty() {
            (second, first)
        } else {
            (first, second)
        };
        let [CostPart::Life(n)] = life.parts() else {
            return None;
        };
        if *n == 0
            || !self.mana.is_empty()
            || !life.mana.is_empty()
            || !pay.parts().is_empty()
            || pay.mana.is_empty()
            || pay.mana.x > 0
            || pay.mana.hybrid.phyrexian() > 0
        {
            return None;
        }
        Some((*n, pay.mana))
    }
}
