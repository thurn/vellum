// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyx-Fleece Ram {1}{W}
//! Enchantment Creature — Sheep, 0/5
//!
//! At the beginning of your upkeep, you gain 1 life.
// End of the generated card header.
// Phase draft 3e9d906fdcf2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NyxFleeceRam
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&gain_life(you(), 1)),
    ])
    .card();
