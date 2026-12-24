// Generated from the card store by `just card header`: notes go below the end marker.
//! Common Bond {1}{G}{W}
//! Instant
//!
//! Put a +1/+1 counter on target creature.
//! Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 1570b49348e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommonBond
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            add_counters(nth_target(1), CounterKind::PlusOne, 1),
        ]))])
    .card();
