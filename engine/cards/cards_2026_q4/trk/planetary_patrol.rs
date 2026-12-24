// Generated from the card store by `just card header`: notes go below the end marker.
//! Planetary Patrol {1}{R}
//! Creature — Scout, 2/2
//!
//! Landfall — Whenever a land you control enters, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 40d3d9293418, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PlanetaryPatrol
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
