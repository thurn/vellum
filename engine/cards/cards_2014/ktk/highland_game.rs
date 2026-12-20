// Generated from the card store by `just card header`: notes go below the end marker.
//! Highland Game {1}{G}
//! Creature — Elk, 2/1
//!
//! When this creature dies, you gain 2 life.
// End of the generated card header.
// Phase draft 90293395dd8a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighlandGame
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 2))])
    .card();
