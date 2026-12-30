// Generated from the card store by `just card header`: notes go below the end marker.
//! Tectonic Instability {2}{R}
//! Enchantment
//!
//! Whenever a land enters, tap all lands its controller controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TectonicInstability
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::Types(Types::LAND)),
    ))
    .effect(&Effect::Tap(permanents(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::ControllerOf(Objects::TriggeredOn)),
    ]))))])
    .card();
