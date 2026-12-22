// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravelgill Axeshark {4}{U/B}
//! Creature — Merfolk Soldier, 3/3
//!
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Phase draft 854441cfd80b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravelgillAxeshark
    .abilities(&[Ability::persist()])
    .card();
