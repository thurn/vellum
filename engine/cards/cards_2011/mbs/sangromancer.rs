// Generated from the card store by `just card header`: notes go below the end marker.
//! Sangromancer {2}{B}{B}
//! Creature — Vampire Shaman, 3/3
//!
//! Flying
//! Whenever a creature an opponent controls dies, you may gain 3 life.
//! Whenever an opponent discards a card, you may gain 3 life.
// End of the generated card header.
// Provisional (unread c3ad91a7c771, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::Sangromancer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &gain_life(you(), 3))),
        Ability::triggered(&Trigger::discards(each_opponent()))
            .effect(&may(you(), &gain_life(you(), 3))),
    ])
    .card();
