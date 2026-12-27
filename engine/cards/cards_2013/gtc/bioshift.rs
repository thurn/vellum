// Generated from the card store by `just card header`: notes go below the end marker.
//! Bioshift {G/U}
//! Instant
//!
//! Move any number of +1/+1 counters from target creature onto another target creature with the
//! same controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bioshift
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::creature().controlled_by_target(0),
        ])
        .effect(&move_any_number_counters(
            target(),
            nth_target(1),
            CounterKind::PlusOne,
        ))])
    .card();
