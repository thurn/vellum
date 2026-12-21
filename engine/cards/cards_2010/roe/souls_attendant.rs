// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul's Attendant {W}
//! Creature — Human Cleric, 1/1
//!
//! Whenever another creature enters, you may gain 1 life.
// End of the generated card header.
// Phase draft 9c9b1f11096c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulsAttendant
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&may(you(), &gain_life(you(), 1)))])
    .card();
