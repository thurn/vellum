// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Celebrant {2}{W}
//! Creature — Kor Cleric, 1/4
//!
//! Whenever this creature or another creature you control enters, you gain 1 life.
// End of the generated card header.
// Provisional (unread 6023e6de81d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KorCelebrant
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1))])
    .card();
