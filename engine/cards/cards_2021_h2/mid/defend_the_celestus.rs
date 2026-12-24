// Generated from the card store by `just card header`: notes go below the end marker.
//! Defend the Celestus {2}{G}{G}
//! Instant
//!
//! Distribute three +1/+1 counters among one, two, or three target creatures you control.
// End of the generated card header.
// Provisional (unread ae06c748a5b0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefendTheCelestus
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .range(1, 3),
        )
        .effect(&distribute_counters(CounterKind::PlusOne, 3))])
    .card();
