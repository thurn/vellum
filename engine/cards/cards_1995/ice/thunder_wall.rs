// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunder Wall {1}{U}{U}
//! Creature — Wall, 0/2
//!
//! Defender (This creature can't attack.)
//! Flying
//! {U}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 58719366bb45: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderWall
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
