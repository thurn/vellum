// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasping Thrull {3}{W}{B}
//! Creature — Thrull, 3/3
//!
//! Flying
//! When this creature enters, it deals 2 damage to each opponent and you gain 2 life.
// End of the generated card header.
// Provisional (unread 7440c4c00f40, rulings, ui): `just set debt` says what is left to settle.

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
