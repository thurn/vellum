// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Vampire {4}{B}{B}
//! Creature — Vampire, 3/2
//!
//! Flying
//! Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the
//! battlefield under its owner's control with a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft 52d8950b6718: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengefulVampire
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::undying()])
    .card();
