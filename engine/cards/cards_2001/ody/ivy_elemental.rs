// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivy Elemental {X}{G}
//! Creature — Elemental, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Phase draft 9af5ededd7b1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IvyElemental
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::X,
    ))])
    .card();
