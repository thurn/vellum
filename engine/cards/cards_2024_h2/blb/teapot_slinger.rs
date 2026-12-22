// Generated from the card store by `just card header`: notes go below the end marker.
//! Teapot Slinger {3}{R}
//! Creature — Raccoon Warrior, 3/4
//!
//! Menace
//! Whenever you expend 4, this creature deals 2 damage to each opponent. (You expend 4 as you spend
//! your fourth total mana to cast spells during a turn.)
// End of the generated card header.
// Phase draft fc5b9367c090: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeapotSlinger
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::expends(Players::You, 4)).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        }),
    ])
    .card();
