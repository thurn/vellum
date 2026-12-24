// Generated from the card store by `just card header`: notes go below the end marker.
//! Primordial Pachyderm {3}{G}
//! Creature — Elephant Avatar, 4/4
//!
//! Reach, trample
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Provisional (unread bf4726873265, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimordialPachyderm
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
