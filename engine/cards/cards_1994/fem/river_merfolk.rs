// Generated from the card store by `just card header`: notes go below the end marker.
//! River Merfolk {U}{U}
//! Creature — Merfolk, 2/1
//!
//! {U}: This creature gains mountainwalk until end of turn. (It can't be blocked as long as
//! defending player controls a Mountain.)
// End of the generated card header.
// Provisional (unread b61503380193, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverMerfolk
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::MOUNTAINWALK)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
