// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiln Walker {3}
//! Artifact Creature — Phyrexian Construct, 0/3
//!
//! Whenever this creature attacks, it gets +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 25ba36c83c40, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KilnWalker
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(3, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
