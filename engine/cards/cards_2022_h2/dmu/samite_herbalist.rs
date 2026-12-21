// Generated from the card store by `just card header`: notes go below the end marker.
//! Samite Herbalist {1}{W}
//! Creature — Human Cleric, 2/1
//!
//! Whenever this creature becomes tapped, you gain 1 life and scry 1. (Look at the top card of your
//! library. You may put that card on the bottom.)
// End of the generated card header.
// Phase draft 484e9113d0f8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamiteHerbalist
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .effect(&sequence(&[gain_life(you(), 1), scry(you(), 1)]))])
    .card();
