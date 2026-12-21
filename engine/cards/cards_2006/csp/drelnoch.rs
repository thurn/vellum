// Generated from the card store by `just card header`: notes go below the end marker.
//! Drelnoch {4}{U}
//! Creature — Yeti Mutant, 3/3
//!
//! Whenever this creature becomes blocked, you may draw two cards.
// End of the generated card header.
// Phase draft 76b27ec84617: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Drelnoch
    .abilities(
        &[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&may(you(), &draw(you(), 2)))],
    )
    .card();
