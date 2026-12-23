// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyclave Shadowcat {3}{B}
//! Creature — Cat Horror, 3/3
//!
//! {1}{B}, Sacrifice another creature: Put a +1/+1 counter on this creature.
//! Whenever a creature you control with a +1/+1 counter on it dies, draw a card.
// End of the generated card header.
// Phase draft 1eef71990272: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
);

pub static CARD: CardDef = Printed::SkyclaveShadowcat
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .card();
