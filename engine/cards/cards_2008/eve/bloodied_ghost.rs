// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodied Ghost {1}{W/B}{W/B}
//! Creature — Spirit, 3/3
//!
//! Flying
//! This creature enters with a -1/-1 counter on it.
// End of the generated card header.
// Phase draft 173ebe252bbc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodiedGhost
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::MinusOne,
        &Amount::Fixed(1),
    ))])
    .card();
