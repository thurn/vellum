// Generated from the card store by `just card header`: notes go below the end marker.
//! Surge Conductor {3}
//! Artifact Creature — Robot, 3/2
//!
//! Whenever another nontoken artifact you control enters, proliferate. (Choose any number of
//! permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread d1c7a4f41bdf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SurgeConductor
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&Effect::Proliferate)])
    .card();
