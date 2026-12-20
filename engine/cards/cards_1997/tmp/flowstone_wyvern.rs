// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Wyvern {3}{R}{R}
//! Creature — Drake, 3/3
//!
//! Flying
//! {R}: This creature gets +2/-2 until end of turn.
// End of the generated card header.
// Phase draft 434bc25ec447: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneWyvern
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
