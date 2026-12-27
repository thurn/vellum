//! The costs to attack that are not mana ([`crate::Governed::AttackCostPart`]).

use super::{Chosen, CostAction, CostPart, Measure};
use crate::ids::Zone;

impl CostPart {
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
