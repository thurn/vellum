// Generated from the card store by `just card header`: notes go below the end marker.
//! Battering Sliver {5}{R}
//! Creature — Sliver, 4/4
//!
//! All Sliver creatures have trample.
// End of the generated card header.
// Provisional (unread f0ab0287a798, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BatteringSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
