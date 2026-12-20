// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinsbaile Cavalier {3}{W}
//! Creature — Kithkin Knight, 2/2
//!
//! Knight creatures you control have double strike.
// End of the generated card header.
// Phase draft 26e3e7522577: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KinsbaileCavalier
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Knight),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
