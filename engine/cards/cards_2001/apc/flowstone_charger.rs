// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Charger {2}{R}{W}
//! Creature — Beast, 2/5
//!
//! Whenever this creature attacks, it gets +3/-3 until end of turn.
// End of the generated card header.
// Provisional (unread 7b0ea6463e2d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneCharger
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(3, -3)],
        Duration::EndOfTurn,
    ))])
    .card();
