// Generated from the card store by `just card header`: notes go below the end marker.
//! Kazandu Nectarpot {1}{G}
//! Creature — Insect, 1/3
//!
//! Landfall — Whenever a land you control enters, you gain 1 life.
// End of the generated card header.
// Phase draft 424ecc94a98e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KazanduNectarpot
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&gain_life(you(), 1))])
    .card();
