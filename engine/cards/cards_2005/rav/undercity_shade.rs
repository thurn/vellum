// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercity Shade {4}{B}
//! Creature — Shade, 1/1
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 90bf5becef7a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndercityShade
    .keywords(Keywords::FEAR)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
