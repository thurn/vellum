// Generated from the card store by `just card header`: notes go below the end marker.
//! Glaze Fiend {1}{B}
//! Artifact Creature — Illusion, 0/1
//!
//! Flying
//! Whenever another artifact you control enters, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft e3574c7bdc2d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GlazeFiend
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
