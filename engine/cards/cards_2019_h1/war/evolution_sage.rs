// Generated from the card store by `just card header`: notes go below the end marker.
//! Evolution Sage {2}{G}
//! Creature — Elf Druid, 3/2
//!
//! Landfall — Whenever a land you control enters, proliferate. (Choose any number of permanents
//! and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread 67b094db0dbb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::EvolutionSage
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&Effect::Proliferate)])
    .card();
