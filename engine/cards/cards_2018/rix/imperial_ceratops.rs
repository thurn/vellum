// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperial Ceratops {4}{W}
//! Creature — Dinosaur, 3/5
//!
//! Enrage — Whenever this creature is dealt damage, you gain 2 life.
// End of the generated card header.
// Phase draft f18c584c6b72: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImperialCeratops
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .effect(&gain_life(you(), 2))])
    .card();
