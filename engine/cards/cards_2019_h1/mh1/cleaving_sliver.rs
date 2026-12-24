// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleaving Sliver {3}{R}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control get +2/+0.
// End of the generated card header.
// Provisional (unread c13d6c58bd4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleavingSliver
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
