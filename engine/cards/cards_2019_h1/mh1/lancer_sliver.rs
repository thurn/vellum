// Generated from the card store by `just card header`: notes go below the end marker.
//! Lancer Sliver {2}{W}
//! Creature — Sliver, 2/2
//!
//! Sliver creatures you control have first strike.
// End of the generated card header.
// Phase draft 5f3807b709a0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
