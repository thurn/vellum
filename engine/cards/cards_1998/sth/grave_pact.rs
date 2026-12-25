// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Pact {1}{B}{B}{B}
//! Enchantment
//!
//! Whenever a creature you control dies, each other player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread ffbcbd65686a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GravePact
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sacrifice_chosen(
        Players::EachOther(&Players::You),
        Filter::Types(Types::CREATURE),
        1,
    ))])
    .card();
