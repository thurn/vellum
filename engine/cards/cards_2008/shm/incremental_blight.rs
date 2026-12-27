// Generated from the card store by `just card header`: notes go below the end marker.
//! Incremental Blight {3}{B}{B}
//! Sorcery
//!
//! Put a -1/-1 counter on target creature, two -1/-1 counters on another target creature, and three
//! -1/-1 counters on a third target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncrementalBlight
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::creature().distinct(),
            TargetSpec::creature().distinct(),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::MinusOne, 1),
            add_counters(nth_target(1), CounterKind::MinusOne, 2),
            add_counters(nth_target(2), CounterKind::MinusOne, 3),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
