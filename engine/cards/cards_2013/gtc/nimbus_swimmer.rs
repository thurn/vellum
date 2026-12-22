// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimbus Swimmer {X}{G}{U}
//! Creature — Leviathan, 0/0
//!
//! Flying
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Phase draft c551345f743d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimbusSwimmer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::X,
    ))])
    .card();
