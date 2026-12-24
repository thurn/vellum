// Generated from the card store by `just card header`: notes go below the end marker.
//! Lurking Nightstalker {B}{B}
//! Creature — Nightstalker, 1/1
//!
//! Whenever this creature attacks, it gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread e1d0fd06c267, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LurkingNightstalker
    .abilities(&[whenever_attacks(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
