// Generated from the card store by `just card header`: notes go below the end marker.
//! Warrior Angel {4}{W}{W}
//! Creature — Angel Warrior, 3/4
//!
//! Flying
//! Whenever this creature deals damage, you gain that much life.
// End of the generated card header.
// Phase draft e9df424c2f32: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarriorAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
