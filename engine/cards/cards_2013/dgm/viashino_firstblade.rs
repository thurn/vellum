// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Firstblade {1}{R}{W}
//! Creature — Lizard Soldier, 2/2
//!
//! Haste
//! When this creature enters, it gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 2dd2bffd8a54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoFirstblade
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
