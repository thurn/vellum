// Generated from the card store by `just card header`: notes go below the end marker.
//! Soltari Emissary {1}{W}
//! Creature — Soltari Soldier, 2/1
//!
//! {W}: This creature gains shadow until end of turn. (It can block or be blocked by only creatures
//! with shadow.)
// End of the generated card header.
// Provisional (unread cb119b902fd9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoltariEmissary
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHADOW)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
