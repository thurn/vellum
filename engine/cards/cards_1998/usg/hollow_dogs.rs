// Generated from the card store by `just card header`: notes go below the end marker.
//! Hollow Dogs {4}{B}
//! Creature — Phyrexian Zombie Dog, 3/3
//!
//! Whenever this creature attacks, it gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread c05fddac2c83, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HollowDogs
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
