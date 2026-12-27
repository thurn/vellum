// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Entity {1}{R}
//! Creature — Elemental, 1/1
//!
//! Haste
//! This creature enters with a +1/+1 counter on it for each other spell cast this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormEntity
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::OTHER_SPELLS_CAST_BY_ANYONE,
    ))])
    .card();
