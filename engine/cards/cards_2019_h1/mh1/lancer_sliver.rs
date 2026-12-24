// Generated from the card store by `just card header`: notes go below the end marker.
//! Lancer Sliver {2}{W}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control have first strike.
// End of the generated card header.
// Provisional (unread 5f3807b709a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LancerSliver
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
