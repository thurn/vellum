// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Fire {1}{R}{R}
//! Creature — Wall, 0/5
//!
//! Defender (This creature can't attack.)
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 21f29eab2534: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfFire
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
