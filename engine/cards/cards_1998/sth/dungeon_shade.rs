// Generated from the card store by `just card header`: notes go below the end marker.
//! Dungeon Shade {3}{B}
//! Creature — Shade Spirit, 1/1
//!
//! Flying
//! {B}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft af3c27853971: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DungeonShade
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
