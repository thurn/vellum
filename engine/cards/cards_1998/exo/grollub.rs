// Generated from the card store by `just card header`: notes go below the end marker.
//! Grollub {2}{B}
//! Creature — Beast, 3/3
//!
//! Whenever this creature is dealt damage, each opponent gains that much life.
// End of the generated card header.
// Phase draft d3e65461964b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Grollub
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::GainLife {
            player: each_opponent(),
            amount: Amount::Carried,
        }),
    ])
    .card();
