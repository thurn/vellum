// Generated from the card store by `just card header`: notes go below the end marker.
//! Minotaur Skullcleaver {2}{R}
//! Creature — Minotaur Berserker, 2/2
//!
//! Haste
//! When this creature enters, it gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 8b117756ec58, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinotaurSkullcleaver
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
