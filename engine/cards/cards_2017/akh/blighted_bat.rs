// Generated from the card store by `just card header`: notes go below the end marker.
//! Blighted Bat {2}{B}
//! Creature — Zombie Bat, 2/1
//!
//! Flying
//! {1}: This creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread e910e31b29c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightedBat
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
