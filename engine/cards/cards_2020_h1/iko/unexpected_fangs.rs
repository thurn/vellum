// Generated from the card store by `just card header`: notes go below the end marker.
//! Unexpected Fangs {1}{B}
//! Instant
//!
//! Put a +1/+1 counter and a lifelink counter on target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnexpectedFangs
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&add_counter_kinds(
            target(),
            &[(CounterKind::PlusOne, 1), (CounterKind::Lifelink, 1)],
        ))])
    .card();
