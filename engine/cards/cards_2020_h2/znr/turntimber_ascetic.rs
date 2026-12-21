// Generated from the card store by `just card header`: notes go below the end marker.
//! Turntimber Ascetic {4}{G}
//! Creature — Giant Cleric, 5/4
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Phase draft edacea589716: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurntimberAscetic
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
