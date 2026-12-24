// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaddi Offshoot {G}
//! Creature — Plant, 0/3
//!
//! Defender
//! Landfall — Whenever a land you control enters, you gain 1 life.
// End of the generated card header.
// Provisional (unread 40e1d8edd453, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::JaddiOffshoot
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&gain_life(you(), 1))])
    .card();
