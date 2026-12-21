// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani's Mantra {1}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, you may gain 1 life.
// End of the generated card header.
// Phase draft ca04f4aa060d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AjanisMantra
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &gain_life(you(), 1))),
    ])
    .card();
