// Generated from the card store by `just card header`: notes go below the end marker.
//! Darklit Gargoyle {1}{W}
//! Artifact Creature — Gargoyle, 1/2
//!
//! Flying
//! {B}: This creature gets +2/-1 until end of turn.
// End of the generated card header.
// Phase draft 3f0b98fa6965: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarklitGargoyle
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
