// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging Paladin {2}{W}
//! Creature — Human Knight, 2/2
//!
//! Whenever this creature attacks, it gets +0/+3 until end of turn.
// End of the generated card header.
// Provisional (unread a96fda6e9ab4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargingPaladin
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(0, 3)],
        Duration::EndOfTurn,
    ))])
    .card();
