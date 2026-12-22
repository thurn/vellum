// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Devastator {X}{R}
//! Creature — Dragon Hydra, 0/0
//!
//! Flying, haste
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Phase draft 06b7ce33550d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanDevastator
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::X,
    ))])
    .card();
