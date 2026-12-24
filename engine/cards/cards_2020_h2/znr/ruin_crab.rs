// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruin Crab {U}
//! Creature — Crab, 0/3
//!
//! Landfall — Whenever a land you control enters, each opponent mills three cards. (To mill a card,
//! a player puts the top card of their library into their graveyard.)
// End of the generated card header.
// Provisional (unread 84e9cab2275a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RuinCrab
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&mill(each_opponent(), 3))])
    .card();
