// Generated from the card store by `just card header`: notes go below the end marker.
//! Memorial Team Leader {3}{R}
//! Creature — Kavu Soldier, 4/3
//!
//! During your turn, other creatures you control get +1/+0.
//! Warp {1}{R} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemorialTeamLeader
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            yours(),
        ]))),
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .casting(&[CastingOption::warp(mana("{1}{R}"))])
    .card();
