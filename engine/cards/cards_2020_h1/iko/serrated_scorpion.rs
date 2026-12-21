// Generated from the card store by `just card header`: notes go below the end marker.
//! Serrated Scorpion {B}
//! Creature — Scorpion, 1/2
//!
//! When this creature dies, it deals 2 damage to each opponent and you gain 2 life.
// End of the generated card header.
// Phase draft be4984b02a16: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerratedScorpion
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        },
        gain_life(you(), 2),
    ]))])
    .card();
