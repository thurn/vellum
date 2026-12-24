// Generated from the card store by `just card header`: notes go below the end marker.
//! Might Sliver {4}{G}
//! Creature — Sliver, 2/2
//!
//! All Sliver creatures get +2/+2.
// End of the generated card header.
// Provisional (unread 3df0b8867315, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
