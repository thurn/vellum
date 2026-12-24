// Generated from the card store by `just card header`: notes go below the end marker.
//! Vicious Kavu {1}{B}{R}
//! Creature — Kavu, 2/2
//!
//! Whenever this creature attacks, it gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 4bdfec395d25, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViciousKavu
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
