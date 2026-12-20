// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Elder {W}
//! Creature — Cat Cleric, 1/1
//!
//! Whenever an artifact enters, you may gain 1 life.
// End of the generated card header.
// Phase draft 3c3cca55c12f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
