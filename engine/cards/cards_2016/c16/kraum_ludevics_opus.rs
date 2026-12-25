// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraum, Ludevic's Opus {3}{U}{R}
//! Legendary Creature — Zombie Horror, 4/4
//!
//! Flying, haste
//! Whenever an opponent casts their second spell each turn, draw a card.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread d3d36622cc95, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KraumLudevicsOpus
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(
            &Trigger::casts(Players::EachOpponent, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&draw(you(), 1)),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
