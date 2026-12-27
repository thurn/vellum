// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupted Resolve {1}{U}
//! Instant
//!
//! Counter target spell if its controller is poisoned.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorruptedResolve
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_then(
            Condition::Compare(
                Amount::PlayerCounters(controller_of(target()), CounterKind::Poison),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &counter(target()),
        ))])
    .card();
