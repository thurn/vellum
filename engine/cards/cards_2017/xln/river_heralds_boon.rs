// Generated from the card store by `just card header`: notes go below the end marker.
//! River Heralds' Boon {1}{G}
//! Instant
//!
//! Put a +1/+1 counter on target creature and a +1/+1 counter on up to one target Merfolk.
// End of the generated card header.
// Provisional (unread 8ec59baaab73, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverHeraldsBoon
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Subtype(Subtype::Merfolk)),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            add_counters(nth_target(1), CounterKind::PlusOne, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
