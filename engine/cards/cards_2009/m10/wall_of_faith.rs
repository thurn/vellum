// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Faith {3}{W}
//! Creature — Wall, 0/5
//!
//! Defender (This creature can't attack.)
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft ae2f86b2c9f1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfFaith
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
