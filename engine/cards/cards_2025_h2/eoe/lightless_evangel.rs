// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightless Evangel {1}{B}
//! Creature — Vampire Cleric, 2/2
//!
//! Whenever you sacrifice another creature or artifact, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft fa3b812973b1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::Types(Types::CREATURE),
        Filter::Types(Types::ARTIFACT),
    ])),
);

pub static CARD: CardDef = Printed::LightlessEvangel
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
