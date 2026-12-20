// Generated from the card store by `just card header`: notes go below the end marker.
//! Drifting Shade {3}{B}
//! Creature — Shade, 1/1
//!
//! Flying
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft e60ebe61bfbc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DriftingShade
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
