// Generated from the card store by `just card header`: notes go below the end marker.
//! Courier Griffin {3}{W}
//! Creature — Griffin, 2/3
//!
//! Flying
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Phase draft 3966d50444ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CourierGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
