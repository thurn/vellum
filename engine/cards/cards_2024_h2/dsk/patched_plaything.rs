// Generated from the card store by `just card header`: notes go below the end marker.
//! Patched Plaything {2}{W}
//! Artifact Creature — Toy, 4/3
//!
//! Double strike
//! This creature enters with two -1/-1 counters on it if you cast it from your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you cast it from your hand": read of the spell as the permanent would enter.
const CAST_FROM_YOUR_HAND: Condition = Condition::CastFrom(Objects::This, Zone::Hand);

pub static CARD: CardDef = Printed::PatchedPlaything
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::MinusOne,
        &Amount::Fixed(2),
    ))
    .only_if(&CAST_FROM_YOUR_HAND)])
    .card();
