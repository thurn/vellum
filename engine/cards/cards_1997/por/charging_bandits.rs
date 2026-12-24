// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging Bandits {4}{B}
//! Creature — Human Rogue, 3/3
//!
//! Whenever this creature attacks, it gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread dccff9ba4af6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargingBandits
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
