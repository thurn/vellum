// Generated from the card store by `just card header`: notes go below the end marker.
//! Folk of An-Havva {G}
//! Creature — Human, 1/1
//!
//! Whenever this creature blocks, it gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread b1ed594c441f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FolkOfAnHavva
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
