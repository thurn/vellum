// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivi Ornitier {1}{U}{R}
//! Legendary Creature — Wizard, 0/3
//!
//! {0}: Add X mana in any combination of {U} and/or {R}, where X is Vivi Ornitier's power. Activate
//! only during your turn and only once each turn.
//! Whenever you cast a noncreature spell, put a +1/+1 counter on Vivi Ornitier and it deals 1
//! damage to each opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViviOrnitier
    .abilities(&[
        Ability::mana_of(
            Cost::mana(ManaCost::NONE),
            &[Term::counted_each_of(
                1 << ManaColor::Blue.index() | 1 << ManaColor::Red.index(),
                Amount::Power(this()),
            )],
        )
        .only_if(&Condition::TurnOf(Players::You))
        .once_each_turn(),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ])),
    ])
    .card();
