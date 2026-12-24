// Generated from the card store by `just card header`: notes go below the end marker.
//! Kobold Overlord {1}{R}
//! Creature — Kobold, 1/2
//!
//! First strike
//! Other Kobold creatures you control have first strike.
// End of the generated card header.
// Phase draft 8abfd93197f0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KoboldOverlord
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Kobold),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
