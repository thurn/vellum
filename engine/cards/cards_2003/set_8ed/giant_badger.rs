// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Badger {1}{G}{G}
//! Creature — Badger, 2/2
//!
//! Whenever this creature blocks, it gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread f7d83083697b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantBadger
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
