// Generated from the card store by `just card header`: notes go below the end marker.
//! Khenra Charioteer {1}{R}{G}
//! Creature — Jackal Warrior, 3/3
//!
//! Trample
//! Other creatures you control have trample.
// End of the generated card header.
// Phase draft 28680993087e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KhenraCharioteer
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
