// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Hope {W}
//! Creature — Wall, 0/3
//!
//! Defender (This creature can't attack.)
//! Whenever this creature is dealt damage, you gain that much life.
// End of the generated card header.
// Phase draft 43bedb937fa9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfHope
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
