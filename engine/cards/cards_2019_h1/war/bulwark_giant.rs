// Generated from the card store by `just card header`: notes go below the end marker.
//! Bulwark Giant {5}{W}
//! Creature — Giant Soldier, 3/6
//!
//! When this creature enters, you gain 5 life.
// End of the generated card header.
// Phase draft f72450f9fb61: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BulwarkGiant
    .abilities(&[when_enters(&gain_life(you(), 5))])
    .card();
