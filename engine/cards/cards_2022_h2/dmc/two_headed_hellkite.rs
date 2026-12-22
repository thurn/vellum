// Generated from the card store by `just card header`: notes go below the end marker.
//! Two-Headed Hellkite {1}{W}{U}{B}{R}{G}
//! Creature — Dragon, 5/5
//!
//! Flying, menace, haste
//! Whenever this creature attacks, draw two cards.
// End of the generated card header.
// Phase draft 4416dd9ba61a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwoHeadedHellkite
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::MENACE),
    )
    .abilities(&[whenever_attacks(&draw(you(), 2))])
    .card();
