// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Waltz No. 3 {2}{B}{R}
//! Legendary Creature — Wizard, 2/2
//!
//! Flying, deathtouch
//! Whenever you cast a noncreature spell, Black Waltz No. 3 deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (unread 3c37d7a57fcd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackWaltzNo3
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
        ),
    ])
    .card();
