// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Sliver {4}{R}
//! Creature — Sliver, 3/3
//!
//! Sliver creatures you control get +2/+0.
// End of the generated card header.
// Provisional (unread 9e624519e565, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();
