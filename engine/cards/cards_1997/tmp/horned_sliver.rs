// Generated from the card store by `just card header`: notes go below the end marker.
//! Horned Sliver {2}{G}
//! Creature — Sliver, 2/2
//!
//! All Sliver creatures have trample.
// End of the generated card header.
// Provisional (unread 78c8a81313a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HornedSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
