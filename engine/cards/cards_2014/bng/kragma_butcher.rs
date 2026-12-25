// Generated from the card store by `just card header`: notes go below the end marker.
//! Kragma Butcher {2}{R}
//! Creature — Minotaur Warrior, 2/3
//!
//! Inspired — Whenever this creature becomes untapped, it gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 99757429517d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KragmaButcher
    .abilities(&[Ability::triggered(&Trigger::BECOMES_UNTAPPED)
        .inspired()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
