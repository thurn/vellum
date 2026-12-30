//! The costs to attack that are not mana ([`crate::Governed::AttackCostPart`]), and the costs to
//! block some attackers ([`crate::Governed::BlockCostAgainst`]).

use super::{Chosen, CostAction, CostPart, Measure};
use crate::ids::Zone;

impl CostPart {
    /// Whether a player may pay this part as blockers are declared: an amount of life or of generic
    /// mana.
    pub const fn paid_to_block(&self) -> bool {
        matches!(self, Self::Life(1..) | Self::GenericFor(_))
    }

    /// The action and the objects of a part that a player may pay as attackers are declared: a
    /// number of permanents they control, returned to their owners' hands or sacrificed. `None`
    /// for any other part.
    pub const fn paid_to_attack(&self) -> Option<(CostAction, &Chosen)> {
        if let Self::Chosen(
            action @ (CostAction::ReturnToHand | CostAction::Sacrifice),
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
