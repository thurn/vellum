// Generated from the card store by `just card header`: notes go below the end marker.
//! Torch Drake {3}{U}
//! Creature — Drake, 2/2
//!
//! Flying
//! {1}{R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft bb618c8dbe76: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TorchDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
