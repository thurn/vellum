// Generated from the card store by `just card header`: notes go below the end marker.
//! Mesa Cavalier {2}{W}
//! Creature — Human Knight, 2/1
//!
//! Flying
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Phase draft a79bc9a4e664: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MesaCavalier
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
