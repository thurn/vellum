// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorch Spitter {R}
//! Creature — Elemental Lizard, 1/1
//!
//! Whenever this creature attacks, it deals 1 damage to the player or planeswalker it's attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorchSpitter
    .abilities(&[whenever_attacks(&Effect::DealDamage {
        to: Recipients::AttackedByThis,
        amount: Amount::Fixed(1),
    })])
    .card();
