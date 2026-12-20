// Generated from the card store by `just card header`: notes go below the end marker.
//! Granite Gargoyle {2}{R}
//! Creature — Gargoyle, 2/2
//!
//! Flying
//! {R}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft 5f7956f7888b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraniteGargoyle
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
