// Generated from the card store by `just card header`: notes go below the end marker.
//! Heart Sliver {1}{R}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have haste.
// End of the generated card header.
// Provisional (unread 178676a4b75f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
