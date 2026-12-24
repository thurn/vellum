// Generated from the card store by `just card header`: notes go below the end marker.
//! Two-Headed Sliver {1}{R}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have menace. (They can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread 0807fb674ad7, rulings, ui): `just set debt` says what is left to settle.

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
