// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Sliver {4}{B}
//! Creature — Sliver, 3/3
//!
//! All Sliver creatures have first strike.
// End of the generated card header.
// Provisional (unread 8e68e2923e86, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpittingSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
