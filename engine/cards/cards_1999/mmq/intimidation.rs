// Generated from the card store by `just card header`: notes go below the end marker.
//! Intimidation {2}{B}{B}{B}
//! Enchantment
//!
//! Creatures you control have fear. (They can't be blocked except by artifact creatures and/or
//! black creatures.)
// End of the generated card header.
// Phase draft 4fa501466b60: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Intimidation
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::FEAR)],
    })])
    .card();
