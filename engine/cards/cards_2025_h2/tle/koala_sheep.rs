// Generated from the card store by `just card header`: notes go below the end marker.
//! Koala-Sheep {2}{W}
//! Creature — Bear Sheep, 3/2
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Phase draft 576f171449cb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KoalaSheep
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
