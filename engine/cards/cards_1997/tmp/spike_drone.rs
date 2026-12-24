// Generated from the card store by `just card header`: notes go below the end marker.
//! Spike Drone {G}
//! Creature — Spike Drone, 0/0
//!
//! This creature enters with a +1/+1 counter on it.
//! {2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 825b2f98f5dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpikeDrone
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
