// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Shaman {2}{R}
//! Creature — Human Cleric Shaman, 0/4
//!
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 61080736f1b7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormShaman
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
