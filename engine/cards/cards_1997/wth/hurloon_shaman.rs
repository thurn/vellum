// Generated from the card store by `just card header`: notes go below the end marker.
//! Hurloon Shaman {1}{R}{R}
//! Creature — Minotaur Shaman, 2/3
//!
//! When this creature dies, each player sacrifices a land of their choice.
// End of the generated card header.
// Phase draft e31627edb866: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HurloonShaman
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&sacrifice_chosen(
            each_player(),
            Filter::Types(Types::LAND),
            1,
        ))],
    )
    .card();
