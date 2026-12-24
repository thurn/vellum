// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavern Crawler {2}{R}
//! Creature — Insect, 0/3
//!
//! Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
//! {R}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 738d7063d393, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavernCrawler
    .keywords(Keywords::MOUNTAINWALK)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
