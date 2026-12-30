//! The costs to attack or block that are not mana ([`crate::Governed::AttackCostPart`]), the costs
//! to block some attackers ([`crate::Governed::BlockCostAgainst`]), and what a rule change adds to the
//! cost of an ability.

use super::{Chosen, CostAction, CostPart, Measure};
use crate::ids::Zone;

impl CostPart {
    /// Whether a player may pay this part as blockers are declared: an amount of life or of generic
    /// mana.
    pub const fn paid_to_block(&self) -> bool {
        matches!(self, Self::Life(1..) | Self::GenericFor(_))
    }

    /// The action and the objects of a part that a player may pay as attackers are declared: a
    /// number of permanents they control, returned to their owners' hands, sacrificed or tapped.
    /// `None` for any other part. A creature that is tapped is never one that attacks or blocks.
    pub const fn paid_to_attack(&self) -> Option<(CostAction, &Chosen)> {
        if let Self::Chosen(
            action @ (CostAction::ReturnToHand | CostAction::Sacrifice | CostAction::Tap),
            chosen @ Chosen {
                zone: Zone::Battlefield,
                measure: Measure::Count(1..),
                ..
            },
        ) = self
        {
            Some((*action, chosen))
        } else {
            None
        }
    }
}

impl CostPart {
    /// The permanents of a part that a rule change may add to what an activated ability costs
    /// ([`crate::Governed::AbilityCostPart`]): a number of them, sacrificed. `None` for any other part.
    pub const fn adds_to_abilities(&self) -> Option<&Chosen> {
        match self.paid_to_attack() {
            Some((CostAction::Sacrifice, chosen)) => Some(chosen),
            _ => None,
        }
    }
}
