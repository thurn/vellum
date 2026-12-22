// Generated from the card store by `just card header`: notes go below the end marker.
//! Blightbelly Rat {1}{B}
//! Creature — Phyrexian Rat, 2/2
//!
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
//! When this creature dies, proliferate. (Choose any number of permanents and/or players, then give
//! each another counter of each kind already there.)
// End of the generated card header.
// Phase draft 5836249fb2d9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightbellyRat
    .abilities(&[
        Ability::toxic(1),
        Ability::triggered(&Trigger::DIES).effect(&Effect::Proliferate),
    ])
    .card();
