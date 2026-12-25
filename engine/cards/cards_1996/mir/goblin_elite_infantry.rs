// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Elite Infantry {1}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! Whenever this creature blocks or becomes blocked, it gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread e46b8de782b1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinEliteInfantry
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
