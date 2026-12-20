// Generated from the card store by `just card header`: notes go below the end marker.
//! Firebrand Archer {1}{R}
//! Creature — Human Archer, 2/1
//!
//! Whenever you cast a noncreature spell, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Phase draft 24cac49e5f6f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
