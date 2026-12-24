// Generated from the card store by `just card header`: notes go below the end marker.
//! Spike Hatcher {6}{G}
//! Creature — Spike, 0/0
//!
//! This creature enters with six +1/+1 counters on it.
//! {2}, Remove a +1/+1 counter from this creature: Put a +1/+1 counter on target creature.
//! {1}, Remove a +1/+1 counter from this creature: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 842185a7e473, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpikeHatcher
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(6),
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .effect(&regenerate(this())),
    ])
    .card();
