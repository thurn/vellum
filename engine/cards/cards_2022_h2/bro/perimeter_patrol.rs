// Generated from the card store by `just card header`: notes go below the end marker.
//! Perimeter Patrol {2}{G}
//! Creature — Human Soldier, 3/3
//!
//! Whenever an artifact you control enters, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 9264c440f431: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PerimeterPatrol
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
