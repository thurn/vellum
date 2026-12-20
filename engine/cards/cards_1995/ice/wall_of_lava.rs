// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Lava {1}{R}{R}
//! Creature — Wall, 1/3
//!
//! Defender (This creature can't attack.)
//! {R}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft d3ab780a2df4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfLava
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
