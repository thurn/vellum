// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Wall {2}{R}
//! Creature — Wall, 0/6
//!
//! Defender (This creature can't attack.)
//! {R}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Phase draft aa426eb878df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneWall
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
