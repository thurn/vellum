// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin War Drums {2}{R}
//! Enchantment
//!
//! Creatures you control have menace. (They can't be blocked except by two or more creatures.)
// End of the generated card header.
// Phase draft ba2ed68bb689: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinWarDrums
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::MENACE)],
    })])
    .card();
