// Generated from the card store by `just card header`: notes go below the end marker.
//! Prickly Marmoset {2}{R}
//! Creature — Monkey, 2/3
//!
//! First strike
//! Whenever you cycle a card, this creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 856ca38b9bec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PricklyMarmoset
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(
        &const { Trigger::cycles(Players::You, vellum_card::Subject::A(Filter::Any)) },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
