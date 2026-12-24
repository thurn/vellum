// Generated from the card store by `just card header`: notes go below the end marker.
//! Skeleton Ship {3}{U}{B}
//! Legendary Creature — Skeleton, 0/3
//!
//! When you control no Islands, sacrifice Skeleton Ship.
//! {T}: Put a -1/-1 counter on target creature.
// End of the generated card header.
// Provisional (unread 776d812e365d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkeletonShip
    .abilities(&[
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Island),
                yours(),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
    ])
    .card();
