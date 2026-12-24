// Generated from the card store by `just card header`: notes go below the end marker.
//! Fury Sliver {5}{R}
//! Creature — Sliver, 3/3
//!
//! All Sliver creatures have double strike.
// End of the generated card header.
// Provisional (unread 5ba224d5b7a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurySliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
