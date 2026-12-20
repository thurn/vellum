// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasping Thrull {3}{W}{B}
//! Creature — Thrull, 3/3
//!
//! Flying
//! When this creature enters, it deals 2 damage to each opponent and you gain 2 life.
// End of the generated card header.
// Phase draft 7440c4c00f40: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraspingThrull
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        },
        gain_life(you(), 2),
    ]))])
    .card();
