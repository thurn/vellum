// Generated from the card store by `just card header`: notes go below the end marker.
//! The Frightful Four {3}{B}
//! Legendary Creature — Villain, 4/4
//!
//! Menace
//! Whenever an opponent casts their first noncreature spell each turn, that player loses life equal
//! to that spell's mana value.
// End of the generated card header.
// Provisional (unread 74d701eef100, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheFrightfulFour
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::EachOpponent, noncreature())
            .numbered(CastNumber::ByCasterMatching(1)),
    )
    .effect(&Effect::LoseLife {
        player: that_player(),
        amount: Amount::ManaValue(Objects::TriggeredOn),
    })])
    .card();
