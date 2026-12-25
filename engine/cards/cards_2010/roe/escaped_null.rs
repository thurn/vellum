// Generated from the card store by `just card header`: notes go below the end marker.
//! Escaped Null {3}{B}
//! Creature — Zombie Berserker, 1/2
//!
//! Lifelink
//! Whenever this creature blocks or becomes blocked, it gets +5/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 4d238ffe0091, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EscapedNull
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::ModifyPt(5, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
