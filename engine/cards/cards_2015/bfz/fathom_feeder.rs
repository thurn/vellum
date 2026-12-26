// Generated from the card store by `just card header`: notes go below the end marker.
//! Fathom Feeder {U}{B}
//! Creature — Eldrazi Drone, 1/1
//!
//! Devoid (This card has no color.)
//! Deathtouch
//! Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card
//! of their library.)
//! {3}{U}{B}: Draw a card. Each opponent exiles the top card of their library.
// End of the generated card header.
// Provisional (unread 01cd522b4838, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FathomFeeder
    .keywords(Keywords::DEATHTOUCH.union(Keywords::DEVOID))
    .abilities(&[
        Ability::INGEST,
        Ability::activated(Cost::mana(mana("{3}{U}{B}"))).effect(&sequence(&[
            draw(you(), 1),
            exile(top_of_library(&each_opponent(), 1)),
        ])),
    ])
    .card();
