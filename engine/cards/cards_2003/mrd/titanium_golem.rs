// Generated from the card store by `just card header`: notes go below the end marker.
//! Titanium Golem {5}
//! Artifact Creature — Golem, 3/3
//!
//! {1}{W}: This creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft 806fdc2beca9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TitaniumGolem
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
