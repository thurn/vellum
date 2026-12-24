// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraan, Executioner Thane {1}{B}
//! Legendary Creature — Phyrexian Vampire, 2/2
//!
//! Whenever one or more other creatures you control die, each opponent loses 2 life and you gain 2
//! life. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (unread 60f069685f8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::VraanExecutionerThane
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .triggers_once_each_turn()
        .effect(&sequence(&[
            lose_life(each_opponent(), 2),
            gain_life(you(), 2),
        ]))])
    .card();
