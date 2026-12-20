// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifegift {2}{G}
//! Enchantment
//!
//! Whenever a land enters, you may gain 1 life.
// End of the generated card header.
// Phase draft 82ab70c9ba82: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lifegift
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::Types(Types::LAND)),
            )
        },
    )
    .effect(&may(you(), &gain_life(you(), 1)))])
    .card();
