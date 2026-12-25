// Generated from the card store by `just card header`: notes go below the end marker.
//! Slinking Giant {2}{R}{R}
//! Creature — Giant Rogue, 4/4
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! Whenever this creature blocks or becomes blocked, it gets -3/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 10d362a17c11, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlinkingGiant
    .keywords(Keywords::WITHER)
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::ModifyPt(-3, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
