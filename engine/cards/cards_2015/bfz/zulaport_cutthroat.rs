// Generated from the card store by `just card header`: notes go below the end marker.
//! Zulaport Cutthroat {1}{B}
//! Creature — Human Rogue Ally, 1/1
//!
//! Whenever this creature or another creature you control dies, each opponent loses 1 life and you
//! gain 1 life.
// End of the generated card header.
// Provisional (unread 5934d5b32c15, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ZulaportCutthroat
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
