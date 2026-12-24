// Generated from the card store by `just card header`: notes go below the end marker.
//! Spike Feeder {1}{G}{G}
//! Creature — Spike, 0/0
//!
//! This creature enters with two +1/+1 counters on it.
//! {2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
//! Remove a +1/+1 counter from this creature: You gain 2 life.
// End of the generated card header.
// Provisional (unread 073c5863b424, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpikeFeeder
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::PlusOne)]))
            .effect(&gain_life(you(), 2)),
    ])
    .card();
