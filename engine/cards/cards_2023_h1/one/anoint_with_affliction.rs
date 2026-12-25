// Generated from the card store by `just card header`: notes go below the end marker.
//! Anoint with Affliction {1}{B}
//! Instant
//!
//! Exile target creature if it has mana value 3 or less.
//! Corrupted — Exile that creature instead if its controller has three or more poison counters.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Its controller has three or more poison counters."
const CORRUPTED: Condition = Condition::Compare(
    Amount::PlayerCounters(controller_of(target()), CounterKind::Poison),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::AnointWithAffliction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            CORRUPTED,
            &exile(target()),
            &if_then(
                Condition::Is(target(), mana_value_at_most(3)),
                &exile(target()),
            ),
        ))])
    .card();
