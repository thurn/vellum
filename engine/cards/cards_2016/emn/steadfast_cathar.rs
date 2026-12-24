// Generated from the card store by `just card header`: notes go below the end marker.
//! Steadfast Cathar {1}{W}
//! Creature — Human Soldier, 2/1
//!
//! Whenever this creature attacks, it gets +0/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 618213ebade6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteadfastCathar
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(0, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
