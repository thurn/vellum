// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepwood Wolverine {G}
//! Creature — Wolverine, 1/1
//!
//! Whenever this creature becomes blocked, it gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 0a00eacece6d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepwoodWolverine
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
