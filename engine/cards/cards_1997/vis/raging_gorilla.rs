// Generated from the card store by `just card header`: notes go below the end marker.
//! Raging Gorilla {2}{R}
//! Creature — Ape, 2/3
//!
//! Whenever this creature blocks or becomes blocked, it gets +2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 4291e573837c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagingGorilla
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
