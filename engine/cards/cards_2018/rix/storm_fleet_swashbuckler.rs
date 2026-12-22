// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Fleet Swashbuckler {1}{R}
//! Creature — Human Pirate, 2/2
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! This creature has double strike as long as you have the city's blessing.
// End of the generated card header.
// Phase draft 10a70ba019aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormFleetSwashbuckler
    .keywords(Keywords::ASCEND)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Holds(
            Players::You,
            PlayerDesignation::CitysBlessing,
        )),
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
