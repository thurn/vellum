// Generated from the card store by `just card header`: notes go below the end marker.
//! Pterafractyl {X}{G}{U}
//! Creature — Dinosaur Fractal, 1/0
//!
//! Flying
//! This creature enters with X +1/+1 counters on it.
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Phase draft 8389e8a3b208: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pterafractyl
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        when_enters(&gain_life(you(), 2)),
    ])
    .card();
