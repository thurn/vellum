// Generated from the card store by `just card header`: notes go below the end marker.
//! Stand Together {3}{G}{G}
//! Instant
//!
//! Put two +1/+1 counters on target creature and two +1/+1 counters on another target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StandTogether
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            add_counters(nth_target(1), CounterKind::PlusOne, 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
