//! A choice between a sacrifice and mana, offered as an effect resolves.

use super::{Chosen, Cost, CostAction, CostPart, Measure};
use crate::ids::Zone;
use crate::mana::ManaCost;

impl Cost {
    /// The two ways of "you may sacrifice a Food or pay {2}{W}", where this cost is that choice
    /// and nothing more: what the permanent to sacrifice must be, and the mana. The mana is not
    /// zero and has no {X} and no Phyrexian symbol. An effect offers such a cost as it resolves
    /// ([CR 118.12]): "Some spells, activated abilities, and triggered abilities read, \"[Do
    /// something]. If [a player] [does, doesn't, or can't], [effect].\""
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
