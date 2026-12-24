// Generated from the card store by `just card header`: notes go below the end marker.
//! Predatory Sliver {1}{G}
//! Creature — Sliver, 1/1
//!
//! Sliver creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread c4a04b6d63af, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredatorySliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
