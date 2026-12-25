// Generated from the card store by `just card header`: notes go below the end marker.
//! Fanatic of Mogis {3}{R}
//! Creature — Minotaur Shaman, 4/2
//!
//! When this creature enters, it deals damage to each opponent equal to your devotion to red. (Each
//! {R} in the mana costs of permanents you control counts toward your devotion to red.)
// End of the generated card header.
// Provisional (unread fc561f32d9d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FanaticOfMogis
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .recipient_first()
        .effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Devotion {
                players: Players::You,
                colors: Colors::RED,
            },
        })])
    .card();
