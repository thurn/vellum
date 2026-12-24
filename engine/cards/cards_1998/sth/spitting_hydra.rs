// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitting Hydra {3}{R}{R}
//! Creature — Hydra, 0/0
//!
//! This creature enters with four +1/+1 counters on it.
//! {1}{R}, Remove a +1/+1 counter from this creature: It deals 1 damage to target creature.
// End of the generated card header.
// Provisional (unread fd925a9eb089, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpittingHydra
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(4),
        )),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
