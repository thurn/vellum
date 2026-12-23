// Generated from the card store by `just card header`: notes go below the end marker.
//! Mandroid Squadron {1}{W}
//! Artifact Creature — Human Soldier, 0/4
//!
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Phase draft 6e50bc74394b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MandroidSquadron
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
