// Generated from the card store by `just card header`: notes go below the end marker.
//! Lorehold Pledgemage {1}{R/W}{R/W}
//! Creature — Kor Shaman, 2/2
//!
//! First strike
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gets +1/+0
//! until end of turn.
// End of the generated card header.
// Phase draft 98cd24d3ce25: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoreholdPledgemage
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
