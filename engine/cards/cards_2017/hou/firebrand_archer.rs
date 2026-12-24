// Generated from the card store by `just card header`: notes go below the end marker.
//! Firebrand Archer {1}{R}
//! Creature — Human Archer, 2/1
//!
//! Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 24cac49e5f6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirebrandArcher
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();
