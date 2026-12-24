// Generated from the card store by `just card header`: notes go below the end marker.
//! Talon Sliver {1}{W}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have first strike.
// End of the generated card header.
// Provisional (unread f6a5d7dd2eab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalonSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
