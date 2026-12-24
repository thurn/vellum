// Generated from the card store by `just card header`: notes go below the end marker.
//! Kessig Flamebreather {1}{R}
//! Creature — Human Shaman, 1/3
//!
//! Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 96daa8a03e8c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KessigFlamebreather
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();
