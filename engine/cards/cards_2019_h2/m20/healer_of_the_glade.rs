// Generated from the card store by `just card header`: notes go below the end marker.
//! Healer of the Glade {G}
//! Creature — Elemental, 1/2
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Phase draft 93a075f6b5bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HealerOfTheGlade
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
