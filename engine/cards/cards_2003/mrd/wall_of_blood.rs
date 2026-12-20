// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Blood {2}{B}
//! Creature — Wall, 0/2
//!
//! Defender (This creature can't attack.)
//! Pay 1 life: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft e145f2d87122: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfBlood
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(1)])).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
