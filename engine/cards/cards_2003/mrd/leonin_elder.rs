// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Elder {W}
//! Creature — Cat Cleric, 1/1
//!
//! Whenever an artifact enters, you may gain 1 life.
// End of the generated card header.
// Provisional (unread 3c3cca55c12f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninElder
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
            )
        },
    )
    .effect(&may(you(), &gain_life(you(), 1)))])
    .card();
