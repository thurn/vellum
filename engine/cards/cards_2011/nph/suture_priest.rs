// Generated from the card store by `just card header`: notes go below the end marker.
//! Suture Priest {1}{W}
//! Creature — Phyrexian Cleric, 1/1
//!
//! Whenever another creature you control enters, you may gain 1 life.
//! Whenever a creature an opponent controls enters, you may have that player lose 1 life.
// End of the generated card header.
// Provisional (unread 85d074e3f28d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::SuturePriest
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &gain_life(you(), 1))),
        Ability::triggered(&TRIGGER_1).effect(&may(
            you(),
            &lose_life(Players::ControllerOf(that_card()), 1),
        )),
    ])
    .card();
