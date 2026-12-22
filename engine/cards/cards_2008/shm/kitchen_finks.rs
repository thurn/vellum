// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitchen Finks {1}{G/W}{G/W}
//! Creature — Ouphe, 3/2
//!
//! When this creature enters, you gain 2 life.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Phase draft dd6416638ab1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitchenFinks
    .abilities(&[when_enters(&gain_life(you(), 2)), Ability::persist()])
    .card();
