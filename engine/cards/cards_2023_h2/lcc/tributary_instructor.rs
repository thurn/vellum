// Generated from the card store by `just card header`: notes go below the end marker.
//! Tributary Instructor {3}{G}
//! Creature — Merfolk Shaman, 4/4
//!
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! Whenever a creature you control with a +1/+1 counter on it dies, draw a card.
// End of the generated card header.
// Provisional (unread a6c2401e41fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        with_counter(CounterKind::PlusOne),
    ])),
);

pub static CARD: CardDef = Printed::TributaryInstructor
    .abilities(&[
        Ability::mentor(),
        Ability::triggered(&TRIGGER_0).effect(&draw(you(), 1)),
    ])
    .card();
