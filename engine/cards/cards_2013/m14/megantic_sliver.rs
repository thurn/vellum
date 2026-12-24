// Generated from the card store by `just card header`: notes go below the end marker.
//! Megantic Sliver {5}{G}
//! Creature — Sliver, 3/3
//!
//! Sliver creatures you control get +3/+3.
// End of the generated card header.
// Provisional (unread 2ae50de80b08, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeganticSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(3, 3)],
    })])
    .card();
