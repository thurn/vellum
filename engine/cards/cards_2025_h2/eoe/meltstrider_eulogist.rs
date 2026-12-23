// Generated from the card store by `just card header`: notes go below the end marker.
//! Meltstrider Eulogist {2}{G}
//! Creature — Insect Soldier, 3/3
//!
//! Whenever a creature you control with a +1/+1 counter on it dies, draw a card.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNTERED_CREATURE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
);

pub static CARD: CardDef = Printed::MeltstriderEulogist
    .abilities(&[Ability::triggered(&COUNTERED_CREATURE_DIES).effect(&draw(you(), 1))])
    .card();
