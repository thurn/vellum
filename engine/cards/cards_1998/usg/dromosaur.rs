// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromosaur {2}{R}
//! Creature — Dinosaur, 2/3
//!
//! Whenever this creature blocks or becomes blocked, it gets +2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 4e45af5aab99, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dromosaur
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS_OR_BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
