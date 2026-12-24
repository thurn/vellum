// Generated from the card store by `just card header`: notes go below the end marker.
//! Shattered Angel {3}{W}{W}
//! Creature — Phyrexian Angel, 3/3
//!
//! Flying
//! Whenever a land an opponent controls enters, you may gain 3 life.
// End of the generated card header.
// Provisional (unread 7aa41c75765d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::ShatteredAngel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &gain_life(you(), 3)))])
    .card();
