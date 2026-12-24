// Generated from the card store by `just card header`: notes go below the end marker.
//! Enslaved Scout {2}{R}
//! Creature — Goblin Scout, 2/2
//!
//! {2}: This creature gains mountainwalk until end of turn. (It can't be blocked as long as
//! defending player controls a Mountain.)
// End of the generated card header.
// Provisional (unread 79277c7a3ad8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnslavedScout
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::MOUNTAINWALK)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
