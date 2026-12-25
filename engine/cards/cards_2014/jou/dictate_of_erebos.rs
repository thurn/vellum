// Generated from the card store by `just card header`: notes go below the end marker.
//! Dictate of Erebos {3}{B}{B}
//! Enchantment
//!
//! Flash
//! Whenever a creature you control dies, each opponent sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread 7c17fd0a71e7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DictateOfErebos
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sacrifice_chosen(
        each_opponent(),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
