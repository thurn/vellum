// Generated from the card store by `just card header`: notes go below the end marker.
//! Clever Lumimancer {W}
//! Creature — Human Wizard, 0/1
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gets +2/+2
//! until end of turn.
// End of the generated card header.
// Phase draft 55353066160c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleverLumimancer
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
