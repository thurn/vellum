// Generated from the card store by `just card header`: notes go below the end marker.
//! Slaughter Specialist {1}{B}
//! Creature — Vampire Warrior, 3/3
//!
//! When this creature enters, each opponent creates a 1/1 white Human creature token.
//! Whenever a creature an opponent controls dies, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 8735cc1f33d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Slaughter Specialist
static HUMAN: CardDef = Token::HumanTokenW.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::SlaughterSpecialist
    .abilities(&[
        when_enters(&create_tokens(each_opponent(), &HUMAN, 1)),
        Ability::triggered(&TRIGGER_1).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&HUMAN]);
