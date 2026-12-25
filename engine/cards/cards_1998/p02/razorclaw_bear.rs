// Generated from the card store by `just card header`: notes go below the end marker.
//! Razorclaw Bear {2}{G}{G}
//! Creature — Bear, 3/3
//!
//! Whenever this creature becomes blocked, it gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 69173cf2fadc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazorclawBear
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
