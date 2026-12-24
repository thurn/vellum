// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenured Inkcaster {4}{B}
//! Creature — Vampire Warlock, 2/2
//!
//! When this creature enters, put a +1/+1 counter on target creature.
//! Whenever a creature you control with a +1/+1 counter on it attacks, each opponent loses 1 life
//! and you gain 1 life.
// End of the generated card header.
// Provisional (unread d994bd96f314, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
);

pub static CARD: CardDef = Printed::TenuredInkcaster
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();
