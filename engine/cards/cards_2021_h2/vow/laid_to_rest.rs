// Generated from the card store by `just card header`: notes go below the end marker.
//! Laid to Rest {3}{G}
//! Enchantment
//!
//! Whenever a Human you control dies, draw a card.
//! Whenever a creature you control with a +1/+1 counter on it dies, you gain 2 life.
// End of the generated card header.
// Phase draft d709ef5d21bb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ])),
);
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
);

pub static CARD: CardDef = Printed::LaidToRest
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
        Ability::triggered(&TRIGGER_1).effect(&gain_life(you(), 2)),
    ])
    .card();
