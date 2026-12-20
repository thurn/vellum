// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Giant {2}{R}{R}
//! Creature — Giant, 3/3
//!
//! {R}: This creature gets +2/-2 until end of turn.
// End of the generated card header.
// Phase draft 640d9b3c9582: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneGiant
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
