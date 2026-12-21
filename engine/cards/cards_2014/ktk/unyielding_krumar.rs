// Generated from the card store by `just card header`: notes go below the end marker.
//! Unyielding Krumar {3}{B}
//! Creature — Orc Warrior, 3/3
//!
//! {1}{W}: This creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft 3c900c6e9ffb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnyieldingKrumar
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
