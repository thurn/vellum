// Generated from the card store by `just card header`: notes go below the end marker.
//! Grazing Gladehart {2}{G}
//! Creature — Antelope, 2/2
//!
//! Landfall — Whenever a land you control enters, you may gain 2 life.
// End of the generated card header.
// Phase draft dd3fda261ad6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GrazingGladehart
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&may(you(), &gain_life(you(), 2)))])
    .card();
