// Generated from the card store by `just card header`: notes go below the end marker.
//! Two-Headed Hellkite {1}{W}{U}{B}{R}{G}
//! Creature — Dragon, 5/5
//!
//! Flying, menace, haste
//! Whenever this creature attacks, draw two cards.
// End of the generated card header.
// Provisional (unread 4416dd9ba61a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwoHeadedHellkite
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::MENACE),
    )
    .abilities(&[whenever_attacks(&draw(you(), 2))])
    .card();
