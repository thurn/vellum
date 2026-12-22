// Generated from the card store by `just card header`: notes go below the end marker.
//! Folk of An-Havva {G}
//! Creature — Human, 1/1
//!
//! Whenever this creature blocks, it gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft b1ed594c441f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FolkOfAnHavva
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
