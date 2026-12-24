// Generated from the card store by `just card header`: notes go below the end marker.
//! Unyielding Krumar {3}{B}
//! Creature — Orc Warrior, 3/3
//!
//! {1}{W}: This creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 3c900c6e9ffb, rulings, ui): `just set debt` says what is left to settle.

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
