// Generated from the card store by `just card header`: notes go below the end marker.
//! Plated Sliver {W}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures get +0/+1.
// End of the generated card header.
// Provisional (unread b279f38c9e0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlatedSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .card();
