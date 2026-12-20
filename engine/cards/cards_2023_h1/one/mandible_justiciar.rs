// Generated from the card store by `just card header`: notes go below the end marker.
//! Mandible Justiciar {1}{W}
//! Artifact Creature — Phyrexian Cleric, 2/1
//!
//! Lifelink
//! Whenever another artifact you control enters, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 3aa234711cf8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MandibleJusticiar
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
