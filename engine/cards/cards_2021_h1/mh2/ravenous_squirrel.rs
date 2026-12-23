// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Squirrel {B/G}
//! Creature — Squirrel, 1/1
//!
//! Whenever you sacrifice an artifact or creature, put a +1/+1 counter on this creature.
//! {1}{B}{G}, Sacrifice an artifact or creature: You gain 1 life and draw a card.
// End of the generated card header.
// Phase draft f8a718b3ee8b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ])),
);

pub static CARD: CardDef = Printed::RavenousSquirrel
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(
            mana("{1}{B}{G}"),
            &[CostPart::sacrifice(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]))],
        ))
        .effect(&sequence(&[gain_life(you(), 1), draw(you(), 1)])),
    ])
    .card();
