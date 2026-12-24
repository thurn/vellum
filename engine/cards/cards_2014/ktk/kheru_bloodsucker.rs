// Generated from the card store by `just card header`: notes go below the end marker.
//! Kheru Bloodsucker {2}{B}
//! Creature — Vampire, 2/2
//!
//! Whenever a creature you control with toughness 4 or greater dies, each opponent loses 2 life and
//! you gain 2 life.
//! {2}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft b335a9915765: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        toughness_at_least(4),
    ])),
);

pub static CARD: CardDef = Printed::KheruBloodsucker
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            lose_life(each_opponent(), 2),
            gain_life(you(), 2),
        ])),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
