// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Fly {2}{B}
//! Creature — Insect, 2/2
//!
//! Flying
//! Whenever you sacrifice another permanent, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 90f486d9574c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantFly
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const { Trigger::sacrifices(Players::You, vellum_card::Subject::Another(Filter::Any)) },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
