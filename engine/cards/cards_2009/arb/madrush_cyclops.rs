// Generated from the card store by `just card header`: notes go below the end marker.
//! Madrush Cyclops {1}{B}{R}{G}
//! Creature — Cyclops Warrior, 3/4
//!
//! Creatures you control have haste.
// End of the generated card header.
// Phase draft c9eeafdfc951: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MadrushCyclops
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
