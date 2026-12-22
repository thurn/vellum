// Generated from the card store by `just card header`: notes go below the end marker.
//! Molder Beast {4}{G}
//! Creature — Beast, 5/3
//!
//! Trample
//! Whenever an artifact is put into a graveyard from the battlefield, this creature gets +2/+0
//! until end of turn.
// End of the generated card header.
// Phase draft 08899999d968: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MolderBeast
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
            )
        },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
