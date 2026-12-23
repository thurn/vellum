// Generated from the card store by `just card header`: notes go below the end marker.
//! Two-Headed Sliver {1}{R}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have menace. (They can't be blocked except by two or more creatures.)
// End of the generated card header.
// Phase draft 0807fb674ad7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwoHeadedSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::MENACE)],
    })])
    .card();
