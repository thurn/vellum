// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinew Sliver {1}{W}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures get +1/+1.
// End of the generated card header.
// Provisional (unread 0ec70853aa6e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinewSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
