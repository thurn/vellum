// Generated from the card store by `just card header`: notes go below the end marker.
//! Fervor {2}{R}
//! Enchantment
//!
//! Creatures you control have haste. (They can attack and {T} as soon as they come under your
//! control.)
// End of the generated card header.
// Phase draft b482d05b0a6e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fervor
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
