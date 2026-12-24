// Generated from the card store by `just card header`: notes go below the end marker.
//! Shriekdiver {2}{B}
//! Creature — Zombie Bird Warrior, 2/1
//!
//! Flying
//! {1}: This creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 0633cea0cd13, rulings, ui): `just set debt` says what is left to settle.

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
