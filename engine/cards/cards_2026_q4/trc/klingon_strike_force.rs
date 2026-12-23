// Generated from the card store by `just card header`: notes go below the end marker.
//! Klingon Strike Force {3}{R}{R}
//! Creature — Klingon Warrior, 5/5
//!
//! Trample (This creature can deal excess combat damage to the player it's attacking.)
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! When this creature dies, it deals 2 damage to each opponent.
// End of the generated card header.
// Phase draft 98e2b26ac001: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KlingonStrikeForce
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        }),
    ])
    .card();
