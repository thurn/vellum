// Generated from the card store by `just card header`: notes go below the end marker.
//! Serrated Scorpion {B}
//! Creature — Scorpion, 1/2
//!
//! When this creature dies, it deals 2 damage to each opponent and you gain 2 life.
// End of the generated card header.
// Provisional (unread be4984b02a16, rulings, ui): `just set debt` says what is left to settle.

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
