// Generated from the card store by `just card header`: notes go below the end marker.
//! Wakandan Tusker {1}{G/W}
//! Creature — Elephant, 2/3
//!
//! Whenever this creature becomes tapped, you gain 1 life and scry 1. (Look at the top card of your
//! library. You may put that card on the bottom.)
// End of the generated card header.
// Phase draft d8ac92f34907: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakandanTusker
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .effect(&sequence(&[gain_life(you(), 1), scry(you(), 1)]))])
    .card();
