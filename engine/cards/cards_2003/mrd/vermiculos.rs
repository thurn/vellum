// Generated from the card store by `just card header`: notes go below the end marker.
//! Vermiculos {4}{B}
//! Creature — Horror, 1/1
//!
//! Whenever an artifact enters, this creature gets +4/+4 until end of turn.
// End of the generated card header.
// Phase draft 77d642e21dbe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vermiculos
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
            )
        },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(4, 4)],
        Duration::EndOfTurn,
    ))])
    .card();
