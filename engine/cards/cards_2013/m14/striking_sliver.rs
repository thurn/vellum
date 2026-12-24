// Generated from the card store by `just card header`: notes go below the end marker.
//! Striking Sliver {R}
//! Creature — Sliver, 1/1
//!
//! Sliver creatures you control have first strike. (They deal combat damage before creatures
//! without first strike.)
// End of the generated card header.
// Provisional (unread 3a6fdbf13d56, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrikingSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
