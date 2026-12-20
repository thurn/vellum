// Generated from the card store by `just card header`: notes go below the end marker.
//! Emerald Dragonfly {1}{G}
//! Creature — Insect, 1/1
//!
//! Flying
//! {G}{G}: This creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft 7dd6b016f4cf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmeraldDragonfly
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
