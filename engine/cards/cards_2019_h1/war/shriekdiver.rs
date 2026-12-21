// Generated from the card store by `just card header`: notes go below the end marker.
//! Shriekdiver {2}{B}
//! Creature — Zombie Bird Warrior, 2/1
//!
//! Flying
//! {1}: This creature gains haste until end of turn.
// End of the generated card header.
// Phase draft 0633cea0cd13: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shriekdiver
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
