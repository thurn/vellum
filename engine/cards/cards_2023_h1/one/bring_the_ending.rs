// Generated from the card store by `just card header`: notes go below the end marker.
//! Bring the Ending {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2}.
//! Corrupted — Counter that spell instead if its controller has three or more poison counters.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Its controller has three or more poison counters."
const CORRUPTED: Condition = Condition::Compare(
    Amount::PlayerCounters(controller_of(target()), CounterKind::Poison),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::BringTheEnding
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_else(
            CORRUPTED,
            &counter(target()),
            &unless_its_controller_pays(&counter(target()), ManaCost::generic(2)),
        ))])
    .card();
