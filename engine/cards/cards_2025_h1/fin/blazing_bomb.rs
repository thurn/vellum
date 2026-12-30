// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Bomb {R}
//! Creature — Elemental, 1/1
//!
//! Whenever you cast a noncreature spell, if at least four mana was spent to cast it, put a +1/+1
//! counter on this creature.
//! Blow Up — {T}, Sacrifice this creature: It deals damage equal to its power to target creature.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_MANA: Condition = Condition::Compare(
    Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::BlazingBomb
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .only_if(&FOUR_MANA)
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(tap_and_sacrifice())
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Blow Up")])
    .card();
