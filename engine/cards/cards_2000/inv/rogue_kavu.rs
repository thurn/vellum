// Generated from the card store by `just card header`: notes go below the end marker.
//! Rogue Kavu {1}{R}
//! Creature — Kavu, 1/1
//!
//! Whenever this creature attacks alone, it gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 3ed371912e87, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RogueKavu
    .abilities(&[Ability::triggered(
        &const { Trigger::attacks_alone(vellum_card::Subject::This, Players::You) },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
