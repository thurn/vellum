// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging Griffin {3}{W}
//! Creature — Griffin, 2/2
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Whenever this creature attacks, it gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread a79981b1e2c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargingGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
