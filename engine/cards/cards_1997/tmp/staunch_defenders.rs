// Generated from the card store by `just card header`: notes go below the end marker.
//! Staunch Defenders {3}{W}{W}
//! Creature — Human Soldier, 3/4
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Phase draft 8598a3c9f725: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StaunchDefenders
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
