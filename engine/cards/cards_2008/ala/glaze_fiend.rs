// Generated from the card store by `just card header`: notes go below the end marker.
//! Glaze Fiend {1}{B}
//! Artifact Creature — Illusion, 0/1
//!
//! Flying
//! Whenever another artifact you control enters, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread e3574c7bdc2d, rulings, ui): `just set debt` says what is left to settle.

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
