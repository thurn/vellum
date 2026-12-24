// Generated from the card store by `just card header`: notes go below the end marker.
//! Bellowing Tanglewurm {3}{G}{G}
//! Creature — Wurm, 4/4
//!
//! Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that
//! share a color with it.)
//! Other green creatures you control have intimidate.
// End of the generated card header.
// Phase draft 923bf9ed699a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BellowingTanglewurm
    .keywords(Keywords::INTIMIDATE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INTIMIDATE)],
    })])
    .card();
