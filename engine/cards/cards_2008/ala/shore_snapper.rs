// Generated from the card store by `just card header`: notes go below the end marker.
//! Shore Snapper {2}{B}
//! Creature — Beast, 2/2
//!
//! {U}: This creature gains islandwalk until end of turn. (It can't be blocked as long as defending
//! player controls an Island.)
// End of the generated card header.
// Provisional (unread 9ab32ed3b180, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShoreSnapper
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::ISLANDWALK)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
