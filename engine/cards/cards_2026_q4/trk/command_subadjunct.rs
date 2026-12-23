// Generated from the card store by `just card header`: notes go below the end marker.
//! Command Subadjunct {W}
//! Artifact Creature — Borg, 2/1
//!
//! Artifact creatures you control have vigilance.
// End of the generated card header.
// Phase draft 86c2b4fc1bab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommandSubadjunct
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
