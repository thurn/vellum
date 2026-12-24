// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Fly {2}{B}
//! Creature — Insect, 2/2
//!
//! Flying
//! Whenever you sacrifice another permanent, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 90f486d9574c, rulings, ui): `just set debt` says what is left to settle.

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
