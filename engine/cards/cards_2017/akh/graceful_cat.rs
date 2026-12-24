// Generated from the card store by `just card header`: notes go below the end marker.
//! Graceful Cat {2}{W}
//! Creature — Cat, 2/2
//!
//! Whenever this creature attacks, it gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 6ffef4ed33bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GracefulCat
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
