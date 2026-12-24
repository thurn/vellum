// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifegift {2}{G}
//! Enchantment
//!
//! Whenever a land enters, you may gain 1 life.
// End of the generated card header.
// Provisional (unread 82ab70c9ba82, rulings, ui): `just set debt` says what is left to settle.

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
