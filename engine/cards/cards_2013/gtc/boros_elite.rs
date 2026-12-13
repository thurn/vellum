// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Elite {W}
//! Creature — Human Soldier, 1/1
//!
//! Battalion — Whenever this creature and at least two other creatures attack, this creature gets
//! +2/+2 until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosElite
    .abilities(&[battalion(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
