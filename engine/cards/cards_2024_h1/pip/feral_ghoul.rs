// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Ghoul {2}{B}
//! Creature — Zombie Mutant, 2/2
//!
//! Menace
//! Whenever another creature you control dies, put a +1/+1 counter on this creature.
//! When this creature dies, each opponent gets a number of rad counters equal to its power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FeralGhoul
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES).effect(&Effect::AddPlayerCounters {
            player: Players::EachOpponent,
            kind: CounterKind::Rad,
            count: Amount::Power(Objects::This),
        }),
    ])
    .card();
