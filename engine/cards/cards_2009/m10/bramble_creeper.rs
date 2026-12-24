// Generated from the card store by `just card header`: notes go below the end marker.
//! Bramble Creeper {4}{G}
//! Creature — Elemental, 0/3
//!
//! Whenever this creature attacks, it gets +5/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 93a1d3301d3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrambleCreeper
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(5, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
