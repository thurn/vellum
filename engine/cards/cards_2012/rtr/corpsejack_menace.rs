// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpsejack Menace {2}{B}{G}
//! Creature — Fungus, 4/4
//!
//! If one or more +1/+1 counters would be put on a creature you control, twice that many +1/+1
//! counters are put on it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpsejackMenace
    .abilities(&[Ability::replacing(&Replacement::counters_put(
        &creature_you_control(),
        Some(CounterKind::PlusOne),
        false,
        Rewrite::Multiply(2),
    ))])
    .card();
