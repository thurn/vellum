// Generated from the card store by `just card header`: notes go below the end marker.
//! Deeptread Merrow {1}{U}
//! Creature — Merfolk Rogue, 2/1
//!
//! {U}: This creature gains islandwalk until end of turn. (It can't be blocked as long as defending
//! player controls an Island.)
// End of the generated card header.
// Provisional (unread 7eedce4be2ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeeptreadMerrow
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::ISLANDWALK)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
