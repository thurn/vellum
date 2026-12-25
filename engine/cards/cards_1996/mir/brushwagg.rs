// Generated from the card store by `just card header`: notes go below the end marker.
//! Brushwagg {1}{G}{G}
//! Creature — Brushwagg, 3/2
//!
//! Whenever this creature blocks or becomes blocked, it gets -2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread dd522553697a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Brushwagg
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::ModifyPt(-2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
