// Generated from the card store by `just card header`: notes go below the end marker.
//! Primordial Pachyderm {3}{G}
//! Creature — Elephant Avatar, 4/4
//!
//! Reach, trample
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Phase draft bf4726873265: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimordialPachyderm
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
