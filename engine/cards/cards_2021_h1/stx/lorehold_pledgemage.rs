// Generated from the card store by `just card header`: notes go below the end marker.
//! Lorehold Pledgemage {1}{R/W}{R/W}
//! Creature — Kor Shaman, 2/2
//!
//! First strike
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature gets +1/+0
//! until end of turn.
// End of the generated card header.
// Provisional (unread 98cd24d3ce25, rulings, ui): `just set debt` says what is left to settle.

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
